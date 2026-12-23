use algo::{ExecutionOutput, execute_with_native_registry, modules};
use std::env;
fn main() {
    if let Err(e) = run() {
        eprintln!("A2D: {e}");
        std::process::exit(1)
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args_os()
        .nth(1)
        .ok_or("usage: cargo run --manifest-path A2D/Cargo.toml --bin a2d -- <program.algo>")?;
    let path = std::path::PathBuf::from(path);
    let loaded = modules::load_program_with_import_roots(
        &path,
        &[std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))],
    )
    .map_err(|d| format!("{d:?}"))?;
    let signatures = modules::native_signatures(&loaded.native_libraries);
    let mut registry = algo::NativeRegistry::new();
    a2d::register(&mut registry)?;
    let registry = registry.for_signatures(&signatures)?;
    let diagnostics = algo::semantic::analyze_with_native_signatures(&loaded.program, &signatures);
    if !diagnostics.is_empty() {
        return Err(format!("{diagnostics:?}").into());
    }
    let mut io = ExecutionOutput::default();
    execute_with_native_registry(
        &loaded.program,
        &mut io,
        path.parent().unwrap_or(std::path::Path::new(".")),
        &registry,
    )
    .map_err(|d| format!("{d:?}"))?;
    for line in io.lines {
        println!("{line}")
    }
    Ok(())
}
