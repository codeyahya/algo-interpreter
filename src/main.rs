use algo::framework::{FrameworkConfigLayer, FrameworkEnvironment};
use algo::source_positions::LineIndex;
use algo::{
    Diagnostic, execute_in_directory, modules::load_program_with_frameworks,
    semantic::analyze_with_native_signatures,
};
use std::{
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
};

enum DiagnosticsFormat {
    Human,
    Json,
}
struct CliOptions {
    check_only: bool,
    quiet: bool,
    diagnostics_format: DiagnosticsFormat,
    import_roots: Vec<PathBuf>,
    manifest_paths: Vec<PathBuf>,
    source_path: Option<String>,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cwd = match env::current_dir() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Could not determine current directory: {e}");
            std::process::exit(1);
        }
    };
    if args.len() == 1 {
        fail_argument("missing source file or command");
    }
    let first = args[1].as_str();
    // A real .algo file always retains standalone dispatch, even if its basename matches a command.
    if Path::new(first).is_file()
        || matches!(
            first,
            "--check" | "--quiet" | "--diagnostics-format" | "--import-root" | "--native-manifest"
        )
        || first.starts_with("--diagnostics-format=")
        || first.starts_with("--import-root=")
        || first.starts_with("--native-manifest=")
    {
        standalone(&args[1..]);
        return;
    }
    let result = match first {
        "help" | "--help" | "-h" => {
            print!("{}", algo::cli::usage());
            return;
        }
        "--version" | "-V" | "-v" => {
            println!("algo {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        "new" => args
            .get(2)
            .ok_or_else(|| "new requires a project name".to_string())
            .and_then(|name| {
                algo::cli::new_project(name, &cwd)
                    .map(|path| println!("Created Algo project at {}", path.display()))
            }),
        "init" => algo::cli::init_project(&cwd)
            .map(|_| println!("Initialized Algo project in {}", cwd.display())),
        "run" | "check" => project_source(first, args.get(2).map(String::as_str), &cwd),
        "info" => info(&cwd),
        "build" => algo::cli::discover(&cwd).and_then(|p| {
            algo::cli::build(&p)
                .map(|path| println!("Prepared project package at {}", path.display()))
        }),
        "clean" => algo::cli::discover(&cwd).and_then(|p| {
            algo::cli::clean(&p).map(|removed| {
                if removed {
                    println!("Removed {}", p.root.join("build").display())
                } else {
                    println!("No build directory to remove")
                }
            })
        }),
        _ => {
            if first.starts_with('-') {
                fail_argument(&format!("unknown option '{first}'"));
            }
            if first.ends_with(".algo") {
                standalone(&args[1..]);
                return;
            }
            Err(format!(
                "Unknown command '{first}'. Run 'algo help' for usage."
            ))
        }
    };
    if let Err(error) = result {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn project_source(command: &str, argument: Option<&str>, cwd: &Path) -> Result<(), String> {
    let project = algo::cli::discover(cwd)?;
    let path = algo::cli::project_file(&project, argument)?;
    let source = fs::read_to_string(&path)
        .map_err(|e| format!("Could not read '{}': {e}", path.display()))?;
    run(
        &source,
        &path.to_string_lossy(),
        command == "check",
        Some(&project.root),
        DiagnosticsFormat::Human,
        None,
    )
    .map_err(|_| "Source validation or execution failed; see diagnostics above".to_string())
}

fn info(cwd: &Path) -> Result<(), String> {
    let p = algo::cli::discover(cwd)?;
    println!(
        "Project: {}\nVersion: {}\nManifest: {}\nEntry: {}\nRoot: {}",
        p.name,
        p.version,
        p.manifest_path.display(),
        p.entry.display(),
        p.root.display()
    );
    Ok(())
}

fn standalone(args: &[String]) {
    let options = match parse_arguments(args) {
        Ok(v) => v,
        Err(e) => fail_argument(&e),
    };
    let Some(path) = options.source_path.as_deref() else {
        fail_argument("missing source file");
    };
    let source = match fs::read_to_string(path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("I/O error: could not read '{}': {}", path, e);
            std::process::exit(1);
        }
    };
    let explicit = if options.import_roots.is_empty() && options.manifest_paths.is_empty() {
        None
    } else {
        Some(FrameworkConfigLayer {
            import_roots: options.import_roots,
            manifest_paths: options.manifest_paths,
        })
    };
    if let Err(()) = run(
        &source,
        path,
        options.check_only,
        None,
        options.diagnostics_format,
        explicit,
    ) {
        std::process::exit(1);
    }
    let _ = options.quiet;
}

fn parse_arguments(args: &[String]) -> Result<CliOptions, String> {
    let mut check_only = false;
    let mut quiet = false;
    let mut diagnostics_format = DiagnosticsFormat::Human;
    let mut import_roots = Vec::new();
    let mut manifest_paths = Vec::new();
    let mut source_path = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--check" => check_only = true,
            "--quiet" => quiet = true,
            "--help" | "-h" | "--version" | "-v" | "-V" => {
                return Err("help and version must be used without other arguments".into());
            }
            "--diagnostics-format" => {
                index += 1;
                diagnostics_format = parse_format(
                    args.get(index)
                        .ok_or("--diagnostics-format requires human or json")?,
                )?;
            }
            value if value.starts_with("--diagnostics-format=") => {
                diagnostics_format =
                    parse_format(value.trim_start_matches("--diagnostics-format="))?
            }
            "--import-root" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or("--import-root requires a directory path")?;
                import_roots.push(PathBuf::from(value));
            }
            value if value.starts_with("--import-root=") => {
                import_roots.push(PathBuf::from(value.trim_start_matches("--import-root=")));
            }
            "--native-manifest" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or("--native-manifest requires a manifest JSON path")?;
                manifest_paths.push(PathBuf::from(value));
            }
            value if value.starts_with("--native-manifest=") => {
                manifest_paths.push(PathBuf::from(
                    value.trim_start_matches("--native-manifest="),
                ));
            }
            value if value.starts_with('-') => return Err(format!("unknown option '{value}'")),
            value => {
                if source_path.replace(value.to_string()).is_some() {
                    return Err("multiple source files were provided".into());
                }
            }
        }
        index += 1;
    }
    Ok(CliOptions {
        check_only,
        quiet,
        diagnostics_format,
        import_roots,
        manifest_paths,
        source_path,
    })
}
fn parse_format(s: &str) -> Result<DiagnosticsFormat, String> {
    match s {
        "human" => Ok(DiagnosticsFormat::Human),
        "json" => Ok(DiagnosticsFormat::Json),
        _ => Err("diagnostics format must be human or json".into()),
    }
}

fn run(
    source: &str,
    path: &str,
    check_only: bool,
    working_directory: Option<&Path>,
    format: DiagnosticsFormat,
    explicit_frameworks: Option<FrameworkConfigLayer>,
) -> Result<(), ()> {
    let result = (|| -> Result<(), Vec<Diagnostic>> {
        let entry_path = Path::new(path);
        let frameworks = FrameworkEnvironment::discover(Some(entry_path), explicit_frameworks);
        if matches!(format, DiagnosticsFormat::Human) {
            for warning in &frameworks.warnings {
                eprintln!("Warning: {warning}");
            }
        }
        let loaded = load_program_with_frameworks(entry_path, &frameworks).map_err(|d| vec![d])?;
        let program = &loaded.program;
        let mut active_signatures =
            frameworks.active_signatures_for(Some(entry_path), &loaded.import_graph);
        active_signatures.extend(algo::modules::native_signatures(&loaded.native_libraries));
        let mut diagnostics = analyze_with_native_signatures(program, &active_signatures);
        for diagnostic in &mut diagnostics {
            if let Some(file) = loaded.sources.get(diagnostic.span.source_id as usize) {
                diagnostic.filename = Some(file.path.display().to_string());
            }
        }
        if !diagnostics.is_empty() {
            for diagnostic in &mut diagnostics {
                if diagnostic.filename.is_none() {
                    diagnostic.filename = Some(path.to_string());
                }
            }
            return Err(diagnostics);
        }
        if !check_only {
            let directory = working_directory.unwrap_or_else(|| {
                Path::new(path)
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new("."))
            });
            execute_in_directory(program, directory).map_err(|mut d| {
                if let Some(file) = loaded.sources.get(d.span.source_id as usize) {
                    d.filename = Some(file.path.display().to_string());
                } else {
                    d.filename = Some(path.to_string());
                }
                vec![d]
            })?;
        }
        Ok(())
    })();
    match result {
        Ok(()) => Ok(()),
        Err(diagnostics) => {
            match format {
                DiagnosticsFormat::Human => {
                    let mut indexes = HashMap::<String, LineIndex>::new();
                    for d in diagnostics {
                        let key = d.filename.as_deref().unwrap_or(path).to_string();
                        let index = indexes.entry(key.clone()).or_insert_with(|| {
                            let diagnostic_source =
                                fs::read_to_string(&key).unwrap_or_else(|_| source.to_string());
                            LineIndex::new(&diagnostic_source)
                        });
                        eprintln!("{}", d.render_with_index(index));
                    }
                }
                DiagnosticsFormat::Json => {
                    eprintln!("{}", json_diagnostics(&diagnostics, source, path))
                }
            }
            Err(())
        }
    }
}
fn fail_argument(message: &str) -> ! {
    eprintln!("Argument error: {message}");
    eprintln!("{}", algo::cli::usage());
    std::process::exit(2)
}

fn json_diagnostics(diagnostics: &[Diagnostic], source: &str, filename: &str) -> String {
    let mut entries = Vec::new();
    for d in diagnostics {
        let diagnostic_source = d
            .filename
            .as_deref()
            .and_then(|path| fs::read_to_string(path).ok())
            .unwrap_or_else(|| source.to_string());
        let index = LineIndex::new(&diagnostic_source);
        let position = index.byte_to_position(d.span.start);
        let diagnostic_filename = d.filename.as_deref().unwrap_or(filename);
        let line = position.line + 1;
        let column = position.character + 1;
        let source_line = index.line_text(position.line).unwrap_or("");
        entries.push(format!("{{\"category\":\"{}\",\"message\":\"{}\",\"filename\":\"{}\",\"line\":{},\"column\":{},\"sourceLine\":\"{}\"}}", escape(d.category), escape(&d.message), escape(diagnostic_filename), line, column, escape(source_line)));
    }
    format!("[{}]", entries.join(","))
}
fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < '\u{20}' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod diagnostic_tests {
    use super::*;

    #[test]
    fn json_diagnostic_positions_use_shared_utf16_line_index() {
        let diagnostic = Diagnostic::semantic("Example", algo::lexer::Span::new(5, 6))
            .with_filename("unicode.algo");
        let json = json_diagnostics(&[diagnostic], "a😀x", "unicode.algo");
        assert!(json.contains("\"line\":1,\"column\":4"), "{json}");
        assert!(json.contains("\"sourceLine\":\"a😀x\""), "{json}");
    }
}
