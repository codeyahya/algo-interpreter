use std::process::Command;

fn algo_command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_algo"))
}

#[test]
fn cli_help_and_version() {
    let help = algo_command().arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("Usage:"));
    assert!(help.stderr.is_empty());

    let version = algo_command().arg("--version").output().unwrap();
    assert!(version.status.success());
    assert!(String::from_utf8_lossy(&version.stdout).contains("algo "));
}

#[test]
fn cli_executes_valid_program_and_check_does_not_execute() {
    let valid = algo_command()
        .arg("examples/semantic_valid.algo")
        .output()
        .unwrap();
    assert!(valid.status.success());
    assert!(String::from_utf8_lossy(&valid.stdout).contains("Majeur"));

    let check = algo_command()
        .arg("--check")
        .arg("examples/semantic_valid.algo")
        .output()
        .unwrap();
    assert!(check.status.success());
    assert!(check.stdout.is_empty());
    assert!(check.stderr.is_empty());
}

#[test]
fn cli_resolves_relative_file_paths_from_program_directory_for_all_modes() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "algo_cli_file_directory_{}_{}",
        std::process::id(),
        unique
    ));
    let program_directory = root.join("program");
    let caller_directory = root.join("caller");
    fs::create_dir_all(&program_directory).unwrap();
    fs::create_dir_all(&caller_directory).unwrap();

    let program_path = program_directory.join("relative_files.algo");
    fs::write(
        &program_path,
        r#"
Algorithme RelativeFiles
Variables
    f: Fichier texte
    contenu: chaine
Debut
    f = "resultat.txt"
    Ouvrir(f, W)
    ecrire(f, "Alpha")
    Fermer(f)
    Ouvrir(f, A)
    ecrire(f, "Beta")
    Fermer(f)
    Ouvrir(f, L)
    lire(f, contenu)
    Fermer(f)
    Ecrire(contenu)
Fin
"#,
    )
    .unwrap();

    let output = algo_command()
        .current_dir(&caller_directory)
        .arg(&program_path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "AlphaBeta");
    assert_eq!(
        fs::read_to_string(program_directory.join("resultat.txt")).unwrap(),
        "AlphaBeta"
    );
    assert!(!caller_directory.join("resultat.txt").exists());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn cli_file_variables_default_to_the_program_directory() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "algo_cli_default_file_paths_{}_{}",
        std::process::id(),
        unique
    ));
    let program_directory = root.join("program");
    let caller_directory = root.join("caller");
    fs::create_dir_all(&program_directory).unwrap();
    fs::create_dir_all(&caller_directory).unwrap();

    let program_path = program_directory.join("default_paths.algo");
    fs::write(
        &program_path,
        r#"
Algorithme DefaultPaths
Types
    Personne = Struct
        nom: chaine
    FinStruct
Variables
    fTexte: Fichier texte
    fBinaire: Fichier binaire de Personne
    contenu: chaine
    source, destination: Personne
Debut
    Ouvrir(fTexte, W)
    ecrire(fTexte, "Alpha")
    Fermer(fTexte)
    Ouvrir(fTexte, A)
    ecrire(fTexte, "Beta")
    Fermer(fTexte)
    Ouvrir(fTexte, L)
    lire(fTexte, contenu)
    Fermer(fTexte)

    source.nom = "Ahmed"
    Ouvrir(fBinaire, W)
    ecrire(fBinaire, source)
    Fermer(fBinaire)
    Ouvrir(fBinaire, L)
    lire(fBinaire, destination)
    Fermer(fBinaire)
    Ecrire(contenu, destination.nom)
Fin
"#,
    )
    .unwrap();

    let output = algo_command()
        .current_dir(&caller_directory)
        .arg(&program_path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "AlphaBeta Ahmed"
    );
    assert!(program_directory.join("fTexte.txt").exists());
    assert!(program_directory.join("fBinaire.bin").exists());
    assert!(!caller_directory.join("fTexte.txt").exists());
    assert!(!caller_directory.join("fBinaire.bin").exists());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn cli_check_reports_multiple_errors_and_nonzero_exit() {
    let check = algo_command()
        .arg("--check")
        .arg("examples/semantic_multiple_errors.algo")
        .output()
        .unwrap();
    assert!(!check.status.success());
    assert!(check.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&check.stderr);
    assert!(stderr.contains("Cannot assign chaine"));
    assert!(stderr.contains("Undefined variable 'inconnu'"));
}

#[test]
fn cli_json_diagnostics_are_valid_json_and_include_locations() {
    let check = algo_command()
        .arg("--diagnostics-format")
        .arg("json")
        .arg("--check")
        .arg("examples/semantic_multiple_errors.algo")
        .output()
        .unwrap();
    assert!(!check.status.success());
    let stderr = String::from_utf8_lossy(&check.stderr);
    let stderr = stderr.trim();
    assert!(stderr.starts_with('['));
    assert!(stderr.ends_with(']'));
    assert!(stderr.matches("\"filename\":").count() >= 3);
    assert!(stderr.matches("\"line\":").count() >= 3);
    assert!(stderr.matches("\"column\":").count() >= 3);
}

#[test]
fn cli_rejects_missing_file_unknown_option_and_missing_argument() {
    let missing = algo_command()
        .arg("examples/does-not-exist.algo")
        .output()
        .unwrap();
    assert!(!missing.status.success());

    let unknown = algo_command().arg("--unknown").output().unwrap();
    assert_eq!(unknown.status.code(), Some(2));

    let missing_argument = algo_command().arg("--diagnostics-format").output().unwrap();
    assert_eq!(missing_argument.status.code(), Some(2));

    let no_args = algo_command().output().unwrap();
    assert_eq!(no_args.status.code(), Some(2));
}

#[test]
fn cli_quiet_still_executes_and_displays_program_output() {
    let result = algo_command()
        .arg("--quiet")
        .arg("examples/semantic_valid.algo")
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(String::from_utf8_lossy(&result.stdout).contains("Majeur"));
}

#[test]
fn public_library_api_supports_parse_analyze_and_custom_io() {
    use algo::{ExecutionOutput, analyze_source, execute_source_with_io, parse_source};

    let source = r#"
Algorithme Library
Debut
    Ecrire("Library")
Fin
"#;
    let program = parse_source(source).expect("source should parse");
    assert_eq!(program.name, "Library");
    assert!(analyze_source(source).is_empty());
    let mut output = ExecutionOutput::default();
    execute_source_with_io(source, &mut output).expect("source should execute");
    assert_eq!(output.lines, vec!["Library"]);
}

#[test]
fn project_commands_create_run_check_build_info_and_clean() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "algo_project_cli_{}_{}",
        std::process::id(),
        unique
    ));
    fs::create_dir_all(&root).unwrap();
    let created = algo_command()
        .current_dir(&root)
        .args(["new", "My Application"])
        .output()
        .unwrap();
    assert!(
        created.status.success(),
        "{}",
        String::from_utf8_lossy(&created.stderr)
    );
    let project = root.join("My Application");
    assert!(project.join("algo.toml").is_file());
    assert!(project.join("src/main.algo").is_file());
    assert!(!project.join("assets").exists());
    let run = algo_command()
        .current_dir(&project)
        .arg("run")
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(String::from_utf8_lossy(&run.stdout).contains("Hello from Algo!"));
    let check = algo_command()
        .current_dir(&project)
        .arg("check")
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    let info = algo_command()
        .current_dir(&project)
        .arg("info")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&info.stdout).contains("My Application"));
    let build = algo_command()
        .current_dir(&project)
        .arg("build")
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(project.join("build/My Application/src/main.algo").is_file());
    let clean = algo_command()
        .current_dir(&project)
        .arg("clean")
        .output()
        .unwrap();
    assert!(
        clean.status.success(),
        "{}",
        String::from_utf8_lossy(&clean.stderr)
    );
    assert!(!project.join("build").exists());
    assert!(project.join("src/main.algo").is_file());
    fs::remove_dir_all(root).unwrap();
}
