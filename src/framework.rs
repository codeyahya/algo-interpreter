//! Host-agnostic framework discovery, configuration, and import-scoped native metadata.
//!
//! Ordinary Algo programs require no project manifest or framework configuration. When a user,
//! project (`algo.toml`), or editor (LSP `initializationOptions`) configures import roots or
//! native module manifest files, this module resolves them deterministically and activates each
//! framework's native signatures only for files that import that framework's module (or for the
//! framework module itself).

use crate::interpreter::{NativeManifestEntry, NativeModuleManifest, NativeSignature};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

/// A framework `.algo` module embedded in a manifest JSON (`moduleSource`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualModule {
    pub framework: String,
    pub module_name: String,
    pub path: PathBuf,
    pub text: String,
}

/// Resolved import roots, validated native manifests, and non-fatal configuration warnings.
#[derive(Debug, Clone, Default)]
pub struct FrameworkEnvironment {
    pub import_roots: Vec<PathBuf>,
    pub manifests: Vec<NativeModuleManifest>,
    pub virtual_modules: HashMap<String, VirtualModule>,
    pub warnings: Vec<String>,
}

/// Raw configuration entries collected from LSP options, `algo.toml`, or user config.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FrameworkConfigLayer {
    pub import_roots: Vec<PathBuf>,
    pub manifest_paths: Vec<PathBuf>,
}

impl FrameworkEnvironment {
    pub fn empty() -> Self {
        Self::default()
    }

    /// Build a `FrameworkEnvironment` from prioritized configuration layers (highest priority first).
    pub fn from_layers(layers: &[FrameworkConfigLayer]) -> Self {
        let mut env = Self::default();
        let mut seen_roots = Vec::<PathBuf>::new();
        let mut seen_manifests = Vec::<PathBuf>::new();
        let mut seen_frameworks = HashMap::<String, ()>::new();

        for layer in layers {
            for root in &layer.import_roots {
                let normalized = fs::canonicalize(root).unwrap_or_else(|_| root.clone());
                if !seen_roots.contains(&normalized) {
                    if normalized.is_dir() {
                        seen_roots.push(normalized.clone());
                        env.import_roots.push(normalized);
                    } else {
                        env.warnings.push(format!(
                            "Configured framework import root does not exist or is not a directory: '{}'",
                            root.display()
                        ));
                    }
                }
            }
            for manifest_path in &layer.manifest_paths {
                let normalized =
                    fs::canonicalize(manifest_path).unwrap_or_else(|_| manifest_path.clone());
                if seen_manifests.contains(&normalized) {
                    continue;
                }
                seen_manifests.push(normalized.clone());
                match fs::read_to_string(&normalized) {
                    Ok(content) => match NativeModuleManifest::from_json(&content) {
                        Ok(manifest) => {
                            let fw_key = manifest.framework.to_ascii_lowercase();
                            if seen_frameworks.contains_key(&fw_key) {
                                continue;
                            }
                            seen_frameworks.insert(fw_key, ());
                            env.register_manifest(manifest, Some(&normalized));
                        }
                        Err(error) => {
                            env.warnings.push(format!(
                                "Ignoring invalid framework manifest '{}': {error}",
                                manifest_path.display()
                            ));
                        }
                    },
                    Err(error) => {
                        env.warnings.push(format!(
                            "Could not read framework manifest '{}': {error}",
                            manifest_path.display()
                        ));
                    }
                }
            }
        }

        env
    }

    /// Add an already-parsed manifest directly (used by tests and embedding hosts).
    pub fn register_manifest(
        &mut self,
        manifest: NativeModuleManifest,
        manifest_path: Option<&Path>,
    ) {
        let base_dir = manifest_path.and_then(Path::parent);
        if let Some(module_path) = &manifest.module_path {
            let candidate = Path::new(module_path);
            let resolved = if candidate.is_absolute() {
                candidate.to_path_buf()
            } else if let Some(base) = base_dir {
                base.join(candidate)
            } else {
                candidate.to_path_buf()
            };
            if let Some(parent) = resolved.parent()
                && parent.is_dir()
            {
                let canonical_parent =
                    fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
                if !self.import_roots.contains(&canonical_parent) {
                    self.import_roots.push(canonical_parent);
                }
            } else if manifest.module_source.is_none() {
                self.warnings.push(format!(
                    "Framework '{}' modulePath '{}' does not exist",
                    manifest.framework, module_path
                ));
            }
        }
        if let (Some(module_name), Some(module_source)) =
            (&manifest.module, &manifest.module_source)
        {
            let key = module_name.to_ascii_lowercase();
            let synthetic_path = base_dir
                .map(|dir| dir.join(module_name))
                .unwrap_or_else(|| {
                    PathBuf::from(format!(
                        "<framework:{}>/{}",
                        manifest.framework, module_name
                    ))
                });
            self.virtual_modules.entry(key).or_insert(VirtualModule {
                framework: manifest.framework.clone(),
                module_name: module_name.clone(),
                path: synthetic_path,
                text: module_source.clone(),
            });
        }
        self.manifests.push(manifest);
    }

    /// Discover framework configuration from an optional explicit layer (e.g. LSP
    /// `initializationOptions` or CLI flags), optional enclosing `algo.toml`, and optional
    /// user-level `frameworks.toml`.
    pub fn discover(start_path: Option<&Path>, explicit: Option<FrameworkConfigLayer>) -> Self {
        let mut layers = Vec::new();
        if let Some(layer) = explicit {
            layers.push(layer);
        }
        let mut warnings = Vec::new();
        if let Some(start) = start_path {
            match load_project_layer(start) {
                Ok(Some(layer)) => layers.push(layer),
                Ok(None) => {}
                Err(warning) => warnings.push(warning),
            }
        }
        match load_user_layer() {
            Ok(Some(layer)) => layers.push(layer),
            Ok(None) => {}
            Err(warning) => warnings.push(warning),
        }
        let mut env = Self::from_layers(&layers);
        env.warnings.splice(0..0, warnings);
        env
    }

    /// Parse framework configuration from LSP `initializationOptions`.
    /// Accepts `{ "frameworks": { "importRoots": [...], "manifests": [...] } }`
    /// or top-level `{ "importRoots": [...], "manifests": [...] }`.
    pub fn layer_from_lsp_options(
        options: &serde_json::Value,
    ) -> (FrameworkConfigLayer, Vec<String>) {
        let mut layer = FrameworkConfigLayer::default();
        let mut warnings = Vec::new();
        let section = options.get("frameworks").unwrap_or(options);
        if let Some(roots) = section.get("importRoots") {
            match roots.as_array() {
                Some(items) => {
                    for item in items {
                        match item.as_str() {
                            Some(s) if !s.trim().is_empty() => {
                                layer.import_roots.push(PathBuf::from(s.trim()));
                            }
                            Some(_) => {}
                            None => warnings.push(
                                "Ignoring non-string entry in frameworks.importRoots".to_string(),
                            ),
                        }
                    }
                }
                None => warnings.push("frameworks.importRoots must be an array of strings".into()),
            }
        }
        if let Some(manifests) = section.get("manifests") {
            match manifests.as_array() {
                Some(items) => {
                    for item in items {
                        match item.as_str() {
                            Some(s) if !s.trim().is_empty() => {
                                layer.manifest_paths.push(PathBuf::from(s.trim()));
                            }
                            Some(_) => {}
                            None => warnings.push(
                                "Ignoring non-string entry in frameworks.manifests".to_string(),
                            ),
                        }
                    }
                }
                None => warnings.push("frameworks.manifests must be an array of strings".into()),
            }
        }
        (layer, warnings)
    }

    /// Return whether `path` corresponds to a configured framework module itself.
    pub fn is_framework_module_path(&self, path: &Path) -> bool {
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            return false;
        };
        self.manifests.iter().any(|manifest| {
            manifest
                .module
                .as_deref()
                .is_some_and(|module| module_file_name(module).eq_ignore_ascii_case(file_name))
                || manifest.module_path.as_deref().is_some_and(|mp| {
                    Path::new(mp)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|name| name.eq_ignore_ascii_case(file_name))
                })
        })
    }

    /// Collect all native manifest entries whose framework is either the file itself or is
    /// legitimately imported (directly or transitively) via `import_graph`.
    pub fn active_entries_for(
        &self,
        entry_path: Option<&Path>,
        import_graph: &[(PathBuf, PathBuf)],
    ) -> Vec<NativeManifestEntry> {
        let mut entries = Vec::new();
        let mut seen = HashMap::<String, ()>::new();
        for manifest in &self.manifests {
            if manifest_matches_file(manifest, entry_path, import_graph) {
                for entry in &manifest.natives {
                    let key = entry.signature.name.to_ascii_lowercase();
                    if seen.insert(key, ()).is_none() {
                        entries.push(entry.clone());
                    }
                }
            }
        }
        entries.sort_by(|a, b| {
            a.signature
                .name
                .to_ascii_lowercase()
                .cmp(&b.signature.name.to_ascii_lowercase())
                .then_with(|| a.signature.name.cmp(&b.signature.name))
        });
        entries
    }

    pub fn active_signatures_for(
        &self,
        entry_path: Option<&Path>,
        import_graph: &[(PathBuf, PathBuf)],
    ) -> Vec<NativeSignature> {
        self.active_entries_for(entry_path, import_graph)
            .into_iter()
            .map(|entry| entry.signature)
            .collect()
    }
}

fn manifest_matches_file(
    manifest: &NativeModuleManifest,
    entry_path: Option<&Path>,
    import_graph: &[(PathBuf, PathBuf)],
) -> bool {
    let Some(module) = manifest.module.as_deref() else {
        return false;
    };
    let expected_name = module_file_name(module);
    if let Some(path) = entry_path
        && path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case(expected_name))
    {
        return true;
    }
    import_graph.iter().any(|(_, target)| {
        target
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case(expected_name))
    })
}

fn module_file_name(module: &str) -> &str {
    Path::new(module)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(module)
}

fn load_project_layer(start: &Path) -> Result<Option<FrameworkConfigLayer>, String> {
    let mut current = if start.is_dir() {
        fs::canonicalize(start).unwrap_or_else(|_| start.to_path_buf())
    } else {
        let parent = start.parent().unwrap_or(Path::new("."));
        fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf())
    };
    loop {
        let candidate = current.join("algo.toml");
        if candidate.is_file() {
            return parse_toml_frameworks(&candidate);
        }
        if !current.pop() {
            break;
        }
    }
    Ok(None)
}

fn load_user_layer() -> Result<Option<FrameworkConfigLayer>, String> {
    for candidate in user_config_candidates() {
        if candidate.is_file() {
            return parse_toml_frameworks(&candidate);
        }
    }
    Ok(None)
}

fn user_config_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.trim().is_empty()
    {
        candidates.push(PathBuf::from(xdg).join("algo").join("frameworks.toml"));
    }
    if let Ok(appdata) = std::env::var("APPDATA")
        && !appdata.trim().is_empty()
    {
        candidates.push(PathBuf::from(appdata).join("algo").join("frameworks.toml"));
    }
    if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE"))
        && !home.trim().is_empty()
    {
        candidates.push(PathBuf::from(home).join(".algo").join("frameworks.toml"));
    }
    candidates
}

fn parse_toml_frameworks(path: &Path) -> Result<Option<FrameworkConfigLayer>, String> {
    let source = fs::read_to_string(path)
        .map_err(|error| format!("Could not read '{}': {error}", path.display()))?;
    let value: toml::Value = source
        .parse()
        .map_err(|error| format!("Invalid TOML in '{}': {error}", path.display()))?;
    let Some(section) = value.get("frameworks").and_then(toml::Value::as_table) else {
        return Ok(None);
    };
    let base_dir = path.parent().unwrap_or(Path::new("."));
    let resolve = |raw: &str| {
        let p = Path::new(raw);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            base_dir.join(p)
        }
    };
    let mut layer = FrameworkConfigLayer::default();
    if let Some(roots) = section.get("import_roots") {
        let array = roots.as_array().ok_or_else(|| {
            format!(
                "'frameworks.import_roots' in '{}' must be an array",
                path.display()
            )
        })?;
        for item in array {
            let s = item.as_str().ok_or_else(|| {
                format!(
                    "'frameworks.import_roots' entries in '{}' must be strings",
                    path.display()
                )
            })?;
            if !s.trim().is_empty() {
                layer.import_roots.push(resolve(s.trim()));
            }
        }
    }
    if let Some(manifests) = section.get("manifests") {
        let array = manifests.as_array().ok_or_else(|| {
            format!(
                "'frameworks.manifests' in '{}' must be an array",
                path.display()
            )
        })?;
        for item in array {
            let s = item.as_str().ok_or_else(|| {
                format!(
                    "'frameworks.manifests' entries in '{}' must be strings",
                    path.display()
                )
            })?;
            if !s.trim().is_empty() {
                layer.manifest_paths.push(resolve(s.trim()));
            }
        }
    }
    Ok(Some(layer))
}
