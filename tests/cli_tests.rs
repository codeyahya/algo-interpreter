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
fn standalone_algo_file_runs_without_a_project_manifest() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root =
        std::env::temp_dir().join(format!("algo_standalone_{}_{}", std::process::id(), unique));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("main.algo");
    fs::write(
        &source,
        "Algorithme Standalone\nDebut\nEcrire(\"ok\")\nFin\n",
    )
    .unwrap();
    assert!(!root.join("algo.toml").exists());
    let result = algo_command().arg(&source).output().unwrap();
    let _ = fs::remove_dir_all(&root);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&result.stdout).trim(), "ok");
}

#[test]
fn cli_executes_valid_program_and_check_does_not_execute() {
    let valid = algo_command()
        .arg("code_examples/semantic_valid.algo")
        .output()
        .unwrap();
    assert!(valid.status.success());
    assert!(String::from_utf8_lossy(&valid.stdout).contains("Majeur"));

    let check = algo_command()
        .arg("--check")
        .arg("code_examples/semantic_valid.algo")
        .output()
        .unwrap();
    assert!(check.status.success());
    assert!(check.stdout.is_empty());
    assert!(check.stderr.is_empty());
}

#[test]
fn cli_loads_nested_imports_once_and_ignores_module_bodies() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("algo_imports_{}_{}", std::process::id(), unique));
    fs::create_dir_all(root.join("models")).unwrap();
    fs::create_dir_all(root.join("services")).unwrap();
    fs::write(
        root.join("models/student.algo"),
        r#"
Types
    Student = Struct
        name: chaine
    FinStruct
Constantes
    BASE_AGE = 18
Debut
    Ecrire("module body must not run")
Fin
"#,
    )
    .unwrap();
    fs::write(
        root.join("services/registration.algo"),
        r#"
Importer "../models/./student.algo"
Procedure Register(e: Student)
Debut
    Ecrire(e.name, BASE_AGE)
FinProcedure
"#,
    )
    .unwrap();
    fs::write(
        root.join("main.algo"),
        r#"
Algorithme Imports
Importer "models/student.algo"
Importer "services/registration.algo"
Variables
    student: Student
Debut
    student.name = "Ada"
    Register(student)
Fin
"#,
    )
    .unwrap();
    let output = algo_command().arg(root.join("main.algo")).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "Ada 18");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn cli_reports_import_cycles_at_the_import_statement() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "algo_import_cycle_{}_{}",
        std::process::id(),
        unique
    ));
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("main.algo"),
        "Algorithme Main\nImporter \"a.algo\"\nDebut\nFin\n",
    )
    .unwrap();
    fs::write(root.join("a.algo"), "Importer \"b.algo\"\n").unwrap();
    fs::write(root.join("b.algo"), "Importer \"a.algo\"\n").unwrap();
    let output = algo_command().arg(root.join("main.algo")).output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Circular import detected"), "{stderr}");
    assert!(stderr.contains("b.algo:1:"), "{stderr}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn project_run_resolves_imports_from_the_declared_entry_directory() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "algo_project_imports_{}_{}",
        std::process::id(),
        unique
    ));
    fs::create_dir_all(root.join("src/lib")).unwrap();
    fs::write(
        root.join("algo.toml"),
        "[project]\nname = \"ImportProject\"\nversion = \"0.1.0\"\nentry = \"src/main.algo\"\n",
    )
    .unwrap();
    fs::write(
        root.join("src/main.algo"),
        "Algorithme Main\nImporter \"lib/service.algo\"\nDebut\nAfficher()\nFin\n",
    )
    .unwrap();
    fs::write(
        root.join("src/lib/service.algo"),
        "Procedure Afficher()\nDebut\nEcrire(\"project import ok\")\nFinProcedure\n",
    )
    .unwrap();
    let output = algo_command()
        .current_dir(&root)
        .arg("run")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "project import ok"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn imported_function_runtime_error_is_caught_by_entry_handler() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "algo_imported_function_{}_{}",
        std::process::id(),
        unique
    ));
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("main.algo"),
        r#"
Algorithme ImportedFunction
Importer "math.algo"
Variables
    result, zero: entier
Debut
    zero = 0
    Essayer
        result = Quotient(10, zero)
    Attraper
        Ecrire("function error caught")
    Finalement
        Ecrire("caller cleanup")
    FinEssayer
Fin
"#,
    )
    .unwrap();
    fs::write(
        root.join("math.algo"),
        "Fonction Quotient(a, b: entier): entier\nDebut\nQuotient = a / b\nFinFonction\n",
    )
    .unwrap();
    let output = algo_command().arg(root.join("main.algo")).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "function error caught\ncaller cleanup"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn import_failures_are_not_caught_by_runtime_handlers() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "algo_import_failure_{}_{}",
        std::process::id(),
        unique
    ));
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("main.algo"), "Algorithme MissingImport\nImporter \"missing.algo\"\nDebut\nEssayer\nEcrire(1)\nAttraper\nEcrire(\"caught\")\nFinEssayer\nFin\n").unwrap();
    let output = algo_command().arg(root.join("main.algo")).output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Import error") && stderr.contains("missing.algo"),
        "{stderr}"
    );
    assert!(!String::from_utf8_lossy(&output.stdout).contains("caught"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn import_paths_reject_directories_and_non_algo_files() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "algo_import_path_errors_{}_{}",
        std::process::id(),
        unique
    ));
    fs::create_dir_all(root.join("folder")).unwrap();
    fs::write(root.join("notes.txt"), "not Algo").unwrap();
    for (path, expected) in [
        ("folder", "is a directory"),
        ("notes.txt", ".algo extension"),
    ] {
        let source = format!("Algorithme BadImport\nImporter \"{path}\"\nDebut\nFin\n");
        let entry = root.join("main.algo");
        fs::write(&entry, source).unwrap();
        let output = algo_command().arg(&entry).output().unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(expected));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn imported_semantic_diagnostics_keep_their_source_file_and_line() {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "algo_import_diagnostic_{}_{}",
        std::process::id(),
        unique
    ));
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("main.algo"),
        "Algorithme Main\nImporter \"library.algo\"\nDebut\nDoBad()\nFin\n",
    )
    .unwrap();
    fs::write(
        root.join("library.algo"),
        "Procedure DoBad()\nDebut\n    Ecrire(missing_name)\nFinProcedure\n",
    )
    .unwrap();
    let output = algo_command().arg(root.join("main.algo")).output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("library.algo:3:"), "{stderr}");
    assert!(
        stderr.contains("Undefined variable 'missing_name'"),
        "{stderr}"
    );
    fs::remove_dir_all(root).unwrap();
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
        .arg("code_examples/semantic_multiple_errors.algo")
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
        .arg("code_examples/semantic_multiple_errors.algo")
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
        .arg("code_examples/semantic_valid.algo")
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

#[test]
fn optional_algorithme_header_works_for_standalone_and_imported_modules() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "algo_optional_header_{}_{}",
        std::process::id(),
        unique
    ));
    fs::create_dir_all(&root).unwrap();

    // 1. Standalone program without Algorithme
    let standalone_no_header = root.join("standalone_no_header.algo");
    fs::write(
        &standalone_no_header,
        "Variables\n    x: entier\nDebut\n    x = 9\n    Ecrire(x)\nFin\n",
    )
    .unwrap();
    let out = algo_command().arg(&standalone_no_header).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "9");

    // 2. Standalone program with Algorithme
    let standalone_header = root.join("standalone_header.algo");
    fs::write(
        &standalone_header,
        "Algorithme WithHeader\nDebut\n    Ecrire(\"header ok\")\nFin\n",
    )
    .unwrap();
    let out = algo_command().arg(&standalone_header).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "header ok");

    // 3. Imported module without Algorithme + 5. Main calling function from headerless module
    let math_no_header = root.join("math_no_header.algo");
    fs::write(
        &math_no_header,
        "Fonction Add(a, b: entier): entier\nDebut\n    Add = a + b\nFinFonction\n",
    )
    .unwrap();
    let main_header_importing_headerless = root.join("main_with_header.algo");
    fs::write(
        &main_header_importing_headerless,
        "Algorithme Main\nImporter \"math_no_header.algo\"\nDebut\n    Ecrire(Add(20, 22))\nFin\n",
    )
    .unwrap();
    let out = algo_command()
        .arg(&main_header_importing_headerless)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "42");

    // Headerless main importing and calling function from headerless module
    let main_no_header = root.join("main_no_header.algo");
    fs::write(
        &main_no_header,
        "Importer \"math_no_header.algo\"\nDebut\n    Ecrire(Add(3, 4))\nFin\n",
    )
    .unwrap();
    let out = algo_command().arg(&main_no_header).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "7");

    // 4. Imported module with Algorithme
    let math_with_header = root.join("math_with_header.algo");
    fs::write(
        &math_with_header,
        "Algorithme MathLib\nFonction Mul(a, b: entier): entier\nDebut\n    Mul = a * b\nFinFonction\n",
    )
    .unwrap();
    let main_importing_headered = root.join("main_import_headered.algo");
    fs::write(
        &main_importing_headered,
        "Importer \"math_with_header.algo\"\nDebut\n    Ecrire(Mul(6, 7))\nFin\n",
    )
    .unwrap();
    let out = algo_command()
        .arg(&main_importing_headered)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "42");

    // 6. Existing syntax errors remain intact
    let bad_header = root.join("bad_header.algo");
    fs::write(&bad_header, "Algorithme\nDebut\n    Ecrire(1)\nFin\n").unwrap();
    let out = algo_command().arg(&bad_header).output().unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("Expected a program name after 'Algorithme'")
    );

    // Headerless declaration-only file checks and runs cleanly without requiring Debut
    let proc_only = root.join("proc_only.algo");
    fs::write(
        &proc_only,
        "Procedure Hello()\ndebut\n    Ecrire(\"Hello World\")\nfin\n",
    )
    .unwrap();
    let out = algo_command()
        .arg("--check")
        .arg(&proc_only)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let missing_debut = root.join("missing_debut.algo");
    fs::write(
        &missing_debut,
        "Algorithme Incomplete\nVariables\n    x: entier\n",
    )
    .unwrap();
    let out = algo_command().arg(&missing_debut).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Expected 'Debut'"));

    fs::remove_dir_all(root).unwrap();
}
