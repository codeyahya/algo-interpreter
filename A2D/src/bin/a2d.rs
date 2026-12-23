use algo::{ExecutionOutput, execute_with_native_registry, modules};
use std::env;
use std::path::PathBuf;
fn main() {
    if let Err(e) = run() {
        eprintln!("A2D: {e}");
        std::process::exit(1)
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let (path, mut import_roots) = parse_args(env::args_os().skip(1))?;
    // Keep the bundled A2D declarations available while allowing users to add framework roots.
    import_roots.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    let loaded = modules::load_program_with_import_roots(&path, &import_roots)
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

fn parse_args(
    args: impl IntoIterator<Item = std::ffi::OsString>,
) -> Result<(PathBuf, Vec<PathBuf>), Box<dyn std::error::Error>> {
    let mut args = args.into_iter();
    let mut program = None;
    let mut import_roots = Vec::new();
    while let Some(arg) = args.next() {
        if arg == "--import-root" {
            import_roots.push(PathBuf::from(
                args.next()
                    .ok_or("--import-root requires a directory path")?,
            ));
        } else if let Some(value) = arg.to_str().and_then(|s| s.strip_prefix("--import-root=")) {
            if value.is_empty() {
                return Err("--import-root requires a directory path".into());
            }
            import_roots.push(PathBuf::from(value));
        } else if arg.to_string_lossy().starts_with('-') {
            return Err(format!("unknown option '{}'", arg.to_string_lossy()).into());
        } else if program.replace(PathBuf::from(arg)).is_some() {
            return Err("only one entry .algo file may be supplied".into());
        }
    }
    let program =
        program.ok_or("usage: a2d <program.algo> [--import-root <dir>] [--import-root=<dir>]")?;
    Ok((program, import_roots))
}

#[cfg(test)]
mod tests {
    use super::parse_args;
    use std::{ffi::OsString, path::PathBuf};

    #[test]
    fn runner_accepts_import_roots_before_or_after_the_program() {
        let (program, roots) = parse_args([
            OsString::from("--import-root"),
            OsString::from("libraries"),
            OsString::from("main.algo"),
            OsString::from("--import-root=shared"),
        ])
        .unwrap();
        assert_eq!(program, PathBuf::from("main.algo"));
        assert_eq!(roots, [PathBuf::from("libraries"), PathBuf::from("shared")]);
    }
}
