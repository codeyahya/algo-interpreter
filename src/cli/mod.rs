use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct Project {
    pub root: PathBuf,
    pub manifest_path: PathBuf,
    pub name: String,
    pub version: String,
    pub entry: PathBuf,
}

pub fn usage() -> &'static str {
    "Usage:\n  algo <program.algo> [--check] [--quiet] [--diagnostics-format human|json]\n       [--import-root <dir>] [--native-manifest <manifest.json>]\n  algo new <name> | init | run [file.algo] | check [file.algo]\n  algo build | clean | info | help | --version\n\nCommands:\n  new <name>     Create a project in a new directory\n  init           Initialize the current directory\n  run [file]     Run the project entry or a project-relative file\n  check [file]   Validate source without running it\n  build          Prepare build/<project-name> for distribution\n  clean          Remove the generated build directory\n  info           Show project metadata\n\nExamples:\n  algo program.algo\n  algo --check server.algo --native-manifest aserve.manifest.json\n  algo new MyApplication\n  algo run src/test.algo\n  algo check src/main.algo\n"
}

pub fn normalize_identifier(name: &str) -> String {
    let mut result = String::new();
    for c in name.chars() {
        if c.is_alphanumeric() || c == '_' {
            result.push(c);
        } else {
            result.push('_');
        }
    }
    if result.is_empty()
        || !result
            .chars()
            .next()
            .is_some_and(|c| c.is_alphabetic() || c == '_')
    {
        result.insert(0, '_');
    }
    result
}

fn valid_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name != "."
        && name != ".."
        && !name.chars().any(|c| matches!(c, '/' | '\\' | '\0'))
}

fn scaffold(root: &Path, name: &str, create_manifest: bool) -> Result<(), String> {
    if create_manifest {
        let escaped_name = name.replace('\\', "\\\\").replace('"', "\\\"");
        fs::write(
            root.join("algo.toml"),
            format!(
                "[project]\nname = \"{escaped_name}\"\nversion = \"0.1.0\"\nentry = \"src/main.algo\"\n"
            ),
        )
        .map_err(|e| format!("Could not write algo.toml: {e}"))?;
    }
    fs::create_dir_all(root.join("src"))
        .map_err(|e| format!("Could not create src directory: {e}"))?;
    let main = root.join("src/main.algo");
    if !main.exists() {
        fs::write(
            &main,
            format!(
                "Algorithme {}\n\nDebut\n    Ecrire(\"Hello from Algo!\")\nFin\n",
                normalize_identifier(name)
            ),
        )
        .map_err(|e| format!("Could not write src/main.algo: {e}"))?;
    }
    let gitignore = root.join(".gitignore");
    if !gitignore.exists() {
        fs::write(gitignore, "/build/\n*.tmp\n*.log\n")
            .map_err(|e| format!("Could not write .gitignore: {e}"))?;
    }
    Ok(())
}

pub fn new_project(name: &str, cwd: &Path) -> Result<PathBuf, String> {
    if !valid_name(name) {
        return Err(
            "Invalid project name; provide a non-empty directory name without path separators"
                .into(),
        );
    }
    let root = cwd.join(name);
    if root.exists() {
        return Err(format!(
            "Project directory already exists: {}",
            root.display()
        ));
    }
    fs::create_dir_all(&root).map_err(|e| format!("Could not create project directory: {e}"))?;
    scaffold(&root, name, true)?;
    Ok(root)
}

pub fn init_project(cwd: &Path) -> Result<(), String> {
    if cwd.join("algo.toml").exists() {
        return Err("This directory is already initialized (algo.toml exists)".into());
    }
    let name = cwd
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("AlgoProject");
    scaffold(cwd, name, true)
}

pub fn discover(start: &Path) -> Result<Project, String> {
    let mut current =
        fs::canonicalize(start).map_err(|e| format!("Could not resolve project directory: {e}"))?;
    loop {
        let manifest_path = current.join("algo.toml");
        if manifest_path.is_file() {
            let source = fs::read_to_string(&manifest_path)
                .map_err(|e| format!("Could not read manifest {}: {e}", manifest_path.display()))?;
            let value: toml::Value = source
                .parse()
                .map_err(|e| format!("Invalid manifest {}: {e}", manifest_path.display()))?;
            let section = value
                .get("project")
                .and_then(toml::Value::as_table)
                .ok_or("Invalid manifest: missing [project] section")?;
            let field = |key: &str| {
                section
                    .get(key)
                    .and_then(toml::Value::as_str)
                    .map(str::to_owned)
                    .ok_or_else(|| format!("Invalid manifest: missing or invalid project.{key}"))
            };
            let name = field("name")?;
            let version = field("version")?;
            let entry = field("entry")?;
            let entry_path = Path::new(&entry);
            if entry_path.is_absolute()
                || entry_path
                    .components()
                    .any(|c| matches!(c, std::path::Component::ParentDir))
            {
                return Err(
                    "Invalid manifest: entry must be a project-relative path without '..'".into(),
                );
            }
            if !current.join(entry_path).is_file() {
                return Err(format!(
                    "Manifest entry file not found: {}",
                    current.join(entry_path).display()
                ));
            }
            return Ok(Project {
                root: current,
                manifest_path,
                name,
                version,
                entry: entry_path.to_path_buf(),
            });
        }
        if !current.pop() {
            break;
        }
    }
    Err(format!(
        "No algo.toml found in {} or its parent directories; run 'algo init' first",
        start.display()
    ))
}

pub fn project_file(project: &Project, file: Option<&str>) -> Result<PathBuf, String> {
    let relative = file
        .map(PathBuf::from)
        .unwrap_or_else(|| project.entry.clone());
    if relative.is_absolute()
        || relative
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("Project source path must stay within the project root".into());
    }
    let path = project.root.join(relative);
    if !path.is_file() {
        return Err(format!("Source file not found: {}", path.display()));
    }
    Ok(path)
}

pub fn build(project: &Project) -> Result<PathBuf, String> {
    let dest = project.root.join("build").join(&project.name);
    if dest.exists() {
        fs::remove_dir_all(&dest).map_err(|e| format!("Could not replace build output: {e}"))?;
    }
    fs::create_dir_all(&dest).map_err(|e| format!("Could not create build output: {e}"))?;
    copy_project_files(&project.root, &dest, &project.root.join("build"))?;
    Ok(dest)
}

fn copy_project_files(from: &Path, to: &Path, build_root: &Path) -> Result<(), String> {
    for item in fs::read_dir(from).map_err(|e| format!("Could not read project: {e}"))? {
        let item = item.map_err(|e| e.to_string())?;
        let path = item.path();
        let name = item.file_name();
        if path == build_root
            || name == ".git"
            || name == "target"
            || name == "build"
            || name.to_string_lossy().starts_with('.') && name != ".gitignore"
        {
            continue;
        }
        let output = to.join(&name);
        if path.is_dir() {
            fs::create_dir_all(&output).map_err(|e| e.to_string())?;
            copy_project_files(&path, &output, build_root)?;
        } else if path.is_file()
            && !name.to_string_lossy().ends_with('~')
            && !name.to_string_lossy().ends_with(".tmp")
        {
            fs::copy(&path, &output)
                .map_err(|e| format!("Could not copy {}: {e}", path.display()))?;
        }
    }
    Ok(())
}

pub fn clean(project: &Project) -> Result<bool, String> {
    let build = project.root.join("build");
    if !build.exists() {
        return Ok(false);
    }
    if !build.is_dir() {
        return Err("Refusing to remove build path because it is not a directory".into());
    }
    fs::remove_dir_all(build).map_err(|e| format!("Could not remove build directory: {e}"))?;
    Ok(true)
}
