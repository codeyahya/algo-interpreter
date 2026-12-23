use algo::{
    execute_with_native_registry, interpreter::ConsoleIO, modules::load_program_with_import_roots,
    semantic::analyze_with_native_signatures, source_positions::LineIndex,
};
use std::{
    env, fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

fn main() {
    if let Err(error) = run(env::args().skip(1).collect()) {
        eprintln!("Aserve error: {error}");
        std::process::exit(1);
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    match args.as_slice() {
        [command, source] if command == "run" => run_source(Path::new(source)),
        [command] if command == "manifest" => {
            println!("{}", aserve::manifest()?.to_json_pretty()?);
            Ok(())
        }
        [command, flag, output] if command == "manifest" && flag == "--out" => {
            let json = aserve::manifest()?.to_json_pretty()?;
            if let Some(parent) = Path::new(output).parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent).map_err(|error| {
                    format!("Could not create manifest directory '{}': {error}", parent.display())
                })?;
            }
            fs::write(output, format!("{json}\n"))
                .map_err(|error| format!("Could not write manifest '{}': {error}", output))?;
            Ok(())
        }
        [command] if command == "help" || command == "--help" || command == "-h" => {
            println!(
                "Usage:\n  aserve run <application.algo>\n  aserve manifest [--out <manifest.json>]\n\nImport Aserve.algo from your Algo application to use HTTP routes and JSON APIs."
            );
            Ok(())
        }
        _ => Err("Usage: aserve run <application.algo> | aserve manifest [--out <manifest.json>]".into()),
    }
}

fn run_source(source: &Path) -> Result<(), String> {
    let source = fs::canonicalize(source)
        .map_err(|error| format!("Could not open '{}': {error}", source.display()))?;
    let module_root = write_bundled_module()?;
    let loaded = load_program_with_import_roots(&source, std::slice::from_ref(&module_root.0))
        .map_err(|diagnostic| format!("{}", diagnostic))?;
    if !loaded.import_graph.iter().any(|(_, target)| {
        target
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case("Aserve.algo"))
    }) {
        return Err("Application must explicitly import \"Aserve.algo\"".into());
    }
    let registry = aserve::native_registry()?;
    let mut diagnostics = analyze_with_native_signatures(&loaded.program, &registry.signatures());
    if !diagnostics.is_empty() {
        for diagnostic in &mut diagnostics {
            if let Some(file) = loaded.sources.get(diagnostic.span.source_id as usize) {
                diagnostic.filename = Some(file.path.display().to_string());
            }
        }
        for diagnostic in diagnostics {
            let file = diagnostic.filename.as_deref().and_then(|name| {
                loaded
                    .sources
                    .iter()
                    .find(|source| source.path.to_string_lossy() == name)
            });
            let index = file.map(|source| LineIndex::new(&source.text));
            if let Some(index) = &index {
                eprintln!("{}", diagnostic.render_with_index(index));
            } else {
                eprintln!("{diagnostic}");
            }
        }
        return Err("application validation failed".into());
    }
    let directory = source.parent().unwrap_or(Path::new("."));
    execute_with_native_registry(&loaded.program, &mut ConsoleIO, directory, &registry)
        .map_err(|diagnostic| diagnostic.to_string())
}

struct BundledModule(PathBuf);

impl Drop for BundledModule {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write_bundled_module() -> Result<BundledModule, String> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let root = env::temp_dir().join(format!("aserve-{}-{nonce}", std::process::id()));
    fs::create_dir_all(&root)
        .map_err(|error| format!("Could not prepare Aserve module: {error}"))?;
    fs::write(root.join(aserve::ASERVE_MODULE_NAME), aserve::ASERVE_MODULE)
        .map_err(|error| format!("Could not install bundled Aserve module: {error}"))?;
    Ok(BundledModule(root))
}
