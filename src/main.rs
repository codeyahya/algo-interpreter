use algo::{Diagnostic, execute_in_directory, lexer::Lexer, parser::Parser, semantic::analyze};
use std::env;
use std::fs;
use std::path::Path;

enum DiagnosticsFormat {
    Human,
    Json,
}

struct CliOptions {
    check_only: bool,
    _quiet: bool,
    diagnostics_format: DiagnosticsFormat,
    source_path: Option<String>,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && matches!(args[1].as_str(), "--help" | "-h") {
        print!("{}", algo::cli::usage());
        return;
    }
    if args.len() == 2 && matches!(args[1].as_str(), "--version" | "-v") {
        println!("algo {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let options = match parse_arguments(&args) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("Argument error: {}", message);
            eprintln!("{}", algo::cli::usage());
            std::process::exit(2);
        }
    };
    let Some(path) = options.source_path.as_deref() else {
        eprintln!("Argument error: missing source file");
        eprintln!("{}", algo::cli::usage());
        std::process::exit(2);
    };
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("I/O error: could not read '{}': {}", path, error);
            std::process::exit(1);
        }
    };
    match run(&source, path, options.check_only) {
        Ok(()) => {}
        Err(diagnostics) => {
            match options.diagnostics_format {
                DiagnosticsFormat::Human => {
                    for diagnostic in diagnostics {
                        eprintln!("{}", diagnostic.render(&source));
                    }
                }
                DiagnosticsFormat::Json => {
                    eprintln!("{}", json_diagnostics(&diagnostics, &source, path));
                }
            }
            std::process::exit(1);
        }
    }
}

fn parse_arguments(args: &[String]) -> Result<CliOptions, String> {
    let mut check_only = false;
    let mut quiet = false;
    let mut diagnostics_format = DiagnosticsFormat::Human;
    let mut source_path = None;
    let mut index = 1;
    while index < args.len() {
        let argument = args[index].as_str();
        match argument {
            "--check" => check_only = true,
            "--quiet" => quiet = true,
            "--help" | "-h" => return Err("help must be used without other arguments".into()),
            "--version" | "-v" => return Err("version must be used without other arguments".into()),
            "--diagnostics-format" => {
                index += 1;
                let format = args
                    .get(index)
                    .ok_or_else(|| "--diagnostics-format requires human or json".to_string())?;
                diagnostics_format = match format.as_str() {
                    "human" => DiagnosticsFormat::Human,
                    "json" => DiagnosticsFormat::Json,
                    _ => return Err("diagnostics format must be human or json".into()),
                };
            }
            value if value.starts_with("--diagnostics-format=") => {
                let format = value.trim_start_matches("--diagnostics-format=");
                diagnostics_format = match format {
                    "human" => DiagnosticsFormat::Human,
                    "json" => DiagnosticsFormat::Json,
                    _ => return Err("diagnostics format must be human or json".into()),
                };
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown option '{}'", value));
            }
            value => {
                if source_path.is_some() {
                    return Err("multiple source files were provided".into());
                }
                source_path = Some(value.to_string());
            }
        }
        index += 1;
    }
    Ok(CliOptions {
        check_only,
        _quiet: quiet,
        diagnostics_format,
        source_path,
    })
}

fn run(source: &str, path: &str, check_only: bool) -> Result<(), Vec<Diagnostic>> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer
        .tokenize()
        .map_err(|diagnostic| vec![diagnostic.with_filename(path)])?;
    let program = Parser::new(tokens)
        .parse()
        .map_err(|diagnostic| vec![diagnostic.with_filename(path)])?;
    let mut diagnostics = analyze(&program);
    if !diagnostics.is_empty() {
        for diagnostic in &mut diagnostics {
            *diagnostic = diagnostic.clone().with_filename(path);
        }
        return Err(diagnostics);
    }
    if !check_only {
        let working_directory = Path::new(path)
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        execute_in_directory(&program, working_directory)
            .map_err(|diagnostic| vec![diagnostic.with_filename(path)])?;
    }
    Ok(())
}

fn json_diagnostics(diagnostics: &[Diagnostic], source: &str, filename: &str) -> String {
    let mut entries = Vec::new();
    for diagnostic in diagnostics {
        let line = source[..diagnostic.span.start.min(source.len())]
            .chars()
            .filter(|&character| character == '\n')
            .count()
            .saturating_add(1);
        let line_start = source[..diagnostic.span.start.min(source.len())]
            .rfind('\n')
            .map(|index| index + 1)
            .unwrap_or(0);
        let column = diagnostic.span.start.saturating_sub(line_start) + 1;
        let source_line = source.lines().nth(line - 1).unwrap_or("");
        entries.push(format!(
            "{{\"category\":\"{}\",\"message\":\"{}\",\"filename\":\"{}\",\"line\":{},\"column\":{},\"sourceLine\":\"{}\"}}",
            json_escape(diagnostic.category),
            json_escape(&diagnostic.message),
            json_escape(filename),
            line,
            column,
            json_escape(source_line),
        ));
    }
    format!("[{}]", entries.join(","))
}

fn json_escape(value: &str) -> String {
    let mut output = String::new();
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character < '\u{20}' => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }
    output
}
