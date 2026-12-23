use crate::ast::{ImportDeclaration, Program};
use crate::diagnostics::Diagnostic;
use crate::framework::{FrameworkEnvironment, VirtualModule};
use crate::lexer::Lexer;
use crate::parser::Parser;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct SourceFile {
    pub id: u32,
    pub path: PathBuf,
    pub text: String,
    pub is_virtual: bool,
}

#[derive(Debug, Clone)]
pub struct LoadedProgram {
    pub program: Program,
    pub sources: Vec<SourceFile>,
    pub import_graph: Vec<(PathBuf, PathBuf)>,
}

#[derive(Debug, Clone)]
pub(crate) struct ImportedModuleData {
    pub program: Program,
    pub path: PathBuf,
    pub is_virtual: bool,
    pub source_id: u32,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ImportedModulesResult {
    pub imported: Vec<ImportedModuleData>,
    pub sources: Vec<SourceFile>,
    pub import_graph: Vec<(PathBuf, PathBuf)>,
    pub diagnostics: Vec<Diagnostic>,
}

struct Loader {
    sources: Vec<SourceFile>,
    active: Vec<PathBuf>,
    loaded: HashSet<PathBuf>,
    imported: Vec<Program>,
    imported_meta: Vec<ImportedModuleData>,
    import_graph: Vec<(PathBuf, PathBuf)>,
    import_roots: Vec<PathBuf>,
    virtual_modules: HashMap<String, VirtualModule>,
    overrides: HashMap<PathBuf, String>,
}

impl Loader {
    fn new(import_roots: &[PathBuf]) -> Self {
        Self::with_options(import_roots, HashMap::new(), HashMap::new())
    }

    fn with_options(
        import_roots: &[PathBuf],
        virtual_modules: HashMap<String, VirtualModule>,
        overrides: HashMap<PathBuf, String>,
    ) -> Self {
        Self {
            sources: Vec::new(),
            active: Vec::new(),
            loaded: HashSet::new(),
            imported: Vec::new(),
            imported_meta: Vec::new(),
            import_graph: Vec::new(),
            import_roots: import_roots.to_vec(),
            virtual_modules,
            overrides,
        }
    }

    fn resolve_virtual(&self, requested: &Path) -> Option<&VirtualModule> {
        if requested.is_absolute() || requested.components().count() != 1 {
            return None;
        }
        let file_name = requested.file_name()?.to_str()?;
        self.virtual_modules.get(&file_name.to_ascii_lowercase())
    }

    fn load(
        &mut self,
        requested: &Path,
        entry: bool,
        import: Option<(&ImportDeclaration, &Path)>,
        next_source_id_offset: u32,
    ) -> Result<Program, Diagnostic> {
        let virtual_module = if !entry && !requested.exists() {
            self.resolve_virtual(requested).cloned()
        } else {
            None
        };
        let (canonical, is_virtual, virtual_text) = if let Some(vm) = virtual_module {
            (vm.path, true, Some(vm.text))
        } else {
            let canonical = fs::canonicalize(requested).map_err(|error| match import {
                Some((declaration, importer)) => Diagnostic::import(
                    format!(
                        "Could not resolve imported file '{}': {error}",
                        requested.display()
                    ),
                    declaration.span,
                )
                .with_filename(importer.display().to_string()),
                None => Diagnostic::import(
                    format!(
                        "Could not resolve entry file '{}': {error}",
                        requested.display()
                    ),
                    crate::lexer::Span::new(0, 0),
                ),
            })?;
            if canonical.is_dir() {
                let (declaration, importer) = import.expect("imported path has import site");
                return Err(Diagnostic::import(
                    format!(
                        "Imported path '{}' is a directory, expected an .algo file",
                        requested.display()
                    ),
                    declaration.span,
                )
                .with_filename(importer.display().to_string()));
            }
            if !entry
                && canonical
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_none_or(|extension| !extension.eq_ignore_ascii_case("algo"))
            {
                let (declaration, importer) = import.expect("imported path has import site");
                return Err(Diagnostic::import(
                    format!(
                        "Imported path '{}' must have .algo extension",
                        requested.display()
                    ),
                    declaration.span,
                )
                .with_filename(importer.display().to_string()));
            }
            (canonical, false, None)
        };
        if self.active.contains(&canonical) {
            let chain = self
                .active
                .iter()
                .chain(std::iter::once(&canonical))
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(" -> ");
            let (declaration, importer) = import.expect("cycle has import site");
            return Err(Diagnostic::import(
                format!("Circular import detected: {chain}"),
                declaration.span,
            )
            .with_filename(importer.display().to_string()));
        }
        if self.loaded.contains(&canonical) {
            return Ok(Program {
                name: String::new(),
                imports: Vec::new(),
                constants: Vec::new(),
                type_declarations: Vec::new(),
                struct_declarations: Vec::new(),
                variables: Vec::new(),
                procedures: Vec::new(),
                functions: Vec::new(),
                statements: Vec::new(),
            });
        }
        let text = if let Some(override_text) = self.overrides.get(&canonical) {
            override_text.clone()
        } else if let Some(vm_text) = virtual_text {
            vm_text
        } else {
            fs::read_to_string(&canonical).map_err(|error| match import {
                Some((declaration, importer)) => Diagnostic::import(
                    format!(
                        "Could not read imported file '{}': {error}",
                        requested.display()
                    ),
                    declaration.span,
                )
                .with_filename(importer.display().to_string()),
                None => Diagnostic::import(
                    format!(
                        "Could not read entry file '{}': {error}",
                        canonical.display()
                    ),
                    crate::lexer::Span::new(0, 0),
                )
                .with_filename(canonical.display().to_string()),
            })?
        };
        let id = next_source_id_offset + self.sources.len() as u32;
        self.sources.push(SourceFile {
            id,
            path: canonical.clone(),
            text: text.clone(),
            is_virtual,
        });
        let mut tokens = Lexer::new(&text).tokenize().map_err(|mut diagnostic| {
            diagnostic.span.source_id = id;
            diagnostic.with_filename(canonical.display().to_string())
        })?;
        for token in &mut tokens {
            token.span.source_id = id;
        }
        self.active.push(canonical.clone());
        let imports = scan_imports(&tokens);
        for declaration in &imports {
            let target = PathBuf::from(&declaration.path);
            let resolved = if target.is_absolute() {
                target
            } else {
                let local = canonical.parent().unwrap_or(Path::new(".")).join(&target);
                if local.exists() {
                    local
                } else {
                    self.import_roots
                        .iter()
                        .map(|root| root.join(&target))
                        .find(|candidate| candidate.is_file())
                        .unwrap_or(target)
                }
            };
            let graph_target = if let Ok(target_canon) = fs::canonicalize(&resolved) {
                target_canon
            } else if let Some(vm) = self.resolve_virtual(&resolved) {
                vm.path.clone()
            } else {
                resolved.clone()
            };
            self.import_graph.push((canonical.clone(), graph_target));
            let resolved_for_load = if resolved.is_absolute() || resolved.exists() {
                resolved
            } else if self.resolve_virtual(&resolved).is_some() {
                resolved
            } else {
                canonical
                    .parent()
                    .unwrap_or(Path::new("."))
                    .join(&declaration.path)
            };
            self.load(
                &resolved_for_load,
                false,
                Some((declaration, &canonical)),
                next_source_id_offset,
            )?;
        }
        let known_types = self.imported.clone();
        let parser = Parser::new(tokens).with_known_types(&known_types);
        let parsed = if entry {
            parser.parse()
        } else {
            parser.parse_module()
        }
        .map_err(|mut diagnostic| {
            diagnostic.span.source_id = id;
            diagnostic.with_filename(canonical.display().to_string())
        })?;
        self.active.pop();
        self.loaded.insert(canonical.clone());
        if !entry {
            self.imported.push(parsed.clone());
            self.imported_meta.push(ImportedModuleData {
                program: parsed.clone(),
                path: canonical,
                is_virtual,
                source_id: id,
            });
        }
        Ok(parsed)
    }
}

fn scan_imports(tokens: &[crate::lexer::Token]) -> Vec<ImportDeclaration> {
    let mut index = 0;
    while tokens
        .get(index)
        .is_some_and(|token| token.kind == crate::lexer::TokenKind::Newline)
    {
        index += 1;
    }
    if tokens
        .get(index)
        .is_some_and(|token| token.text.eq_ignore_ascii_case("Algorithme"))
    {
        index += 2;
    }
    while tokens
        .get(index)
        .is_some_and(|token| token.kind == crate::lexer::TokenKind::Newline)
    {
        index += 1;
    }
    let mut imports = Vec::new();
    while tokens
        .get(index)
        .is_some_and(|token| token.text.eq_ignore_ascii_case("Importer"))
    {
        let span = tokens[index].span;
        if let Some(path) = tokens
            .get(index + 1)
            .filter(|token| token.kind == crate::lexer::TokenKind::String)
        {
            imports.push(ImportDeclaration {
                path: path.text.clone(),
                span,
            });
            index += 2;
            while tokens
                .get(index)
                .is_some_and(|token| token.kind == crate::lexer::TokenKind::Newline)
            {
                index += 1;
            }
        } else {
            break;
        }
    }
    imports
}

pub fn load_program(path: &Path) -> Result<LoadedProgram, Diagnostic> {
    load_program_with_import_roots(path, &[])
}

/// Load a program using the existing importer-relative lookup first, then optional library roots.
/// Standalone callers of `load_program` retain exactly the existing import behavior.
pub fn load_program_with_import_roots(
    path: &Path,
    import_roots: &[PathBuf],
) -> Result<LoadedProgram, Diagnostic> {
    let mut loader = Loader::new(import_roots);
    let entry = loader.load(path, true, None, 0)?;
    let mut merged = entry.clone();
    merge_imported_declarations(&mut merged, loader.imported);
    Ok(LoadedProgram {
        program: merged,
        sources: loader.sources,
        import_graph: loader.import_graph,
    })
}

/// Load a program with configured framework import roots and embedded virtual modules.
/// Importer-relative lookup always takes precedence over import roots and virtual modules.
pub fn load_program_with_frameworks(
    path: &Path,
    frameworks: &FrameworkEnvironment,
) -> Result<LoadedProgram, Diagnostic> {
    let mut loader = Loader::with_options(
        &frameworks.import_roots,
        frameworks.virtual_modules.clone(),
        HashMap::new(),
    );
    let entry = loader.load(path, true, None, 0)?;
    let mut merged = entry.clone();
    merge_imported_declarations(&mut merged, loader.imported);
    Ok(LoadedProgram {
        program: merged,
        sources: loader.sources,
        import_graph: loader.import_graph,
    })
}

pub(crate) fn load_imported_modules(
    entry_path: Option<&Path>,
    entry_tokens: &[crate::lexer::Token],
    overrides: &HashMap<PathBuf, String>,
    frameworks: &FrameworkEnvironment,
) -> ImportedModulesResult {
    let imports = scan_imports(entry_tokens);
    if imports.is_empty() {
        return ImportedModulesResult::default();
    }
    let Some(entry_path) = entry_path else {
        let mut loader = Loader::with_options(
            &frameworks.import_roots,
            frameworks.virtual_modules.clone(),
            overrides.clone(),
        );
        let mut diagnostics = Vec::new();
        for declaration in &imports {
            let target = PathBuf::from(&declaration.path);
            let resolved = if target.is_absolute() {
                target
            } else {
                frameworks
                    .import_roots
                    .iter()
                    .map(|root| root.join(&target))
                    .find(|candidate| candidate.is_file())
                    .unwrap_or(target)
            };
            if resolved.is_absolute()
                || resolved.exists()
                || loader.resolve_virtual(&resolved).is_some()
            {
                let graph_target = if let Ok(canon) = fs::canonicalize(&resolved) {
                    canon
                } else if let Some(vm) = loader.resolve_virtual(&resolved) {
                    vm.path.clone()
                } else {
                    resolved.clone()
                };
                loader
                    .import_graph
                    .push((PathBuf::from("untitled"), graph_target));
                if let Err(error) = loader.load(
                    &resolved,
                    false,
                    Some((declaration, Path::new("untitled"))),
                    1,
                ) {
                    diagnostics.push(Diagnostic::import(
                        format!(
                            "Error in imported module '{}': {}",
                            declaration.path, error.message
                        ),
                        declaration.span,
                    ));
                }
            } else {
                diagnostics.push(Diagnostic::import(
                    "Importer requires a saved .algo file path",
                    declaration.span,
                ));
            }
        }
        return ImportedModulesResult {
            imported: loader.imported_meta,
            sources: loader.sources,
            import_graph: loader.import_graph,
            diagnostics,
        };
    };
    let entry_canonical = fs::canonicalize(entry_path).unwrap_or_else(|_| entry_path.to_path_buf());
    let mut loader = Loader::with_options(
        &frameworks.import_roots,
        frameworks.virtual_modules.clone(),
        overrides.clone(),
    );
    loader.active.push(entry_canonical.clone());
    let mut diagnostics = Vec::new();
    for declaration in &imports {
        let target = PathBuf::from(&declaration.path);
        let resolved = if target.is_absolute() {
            target
        } else {
            let local = entry_canonical
                .parent()
                .unwrap_or(Path::new("."))
                .join(&target);
            if local.exists() {
                local
            } else {
                frameworks
                    .import_roots
                    .iter()
                    .map(|root| root.join(&target))
                    .find(|candidate| candidate.is_file())
                    .unwrap_or(target)
            }
        };
        let graph_target = if let Ok(canon) = fs::canonicalize(&resolved) {
            canon
        } else if let Some(vm) = loader.resolve_virtual(&resolved) {
            vm.path.clone()
        } else {
            entry_canonical
                .parent()
                .unwrap_or(Path::new("."))
                .join(&declaration.path)
        };
        loader
            .import_graph
            .push((entry_canonical.clone(), graph_target));
        let resolved_for_load = if resolved.is_absolute()
            || resolved.exists()
            || loader.resolve_virtual(&resolved).is_some()
        {
            resolved
        } else {
            entry_canonical
                .parent()
                .unwrap_or(Path::new("."))
                .join(&declaration.path)
        };
        if let Err(error) = loader.load(
            &resolved_for_load,
            false,
            Some((declaration, &entry_canonical)),
            1,
        ) {
            let mut reported = error;
            if reported.span.source_id != 0 {
                reported = Diagnostic::import(
                    format!(
                        "Error in imported module '{}': {}",
                        declaration.path, reported.message
                    ),
                    declaration.span,
                );
            }
            diagnostics.push(reported);
        }
    }
    ImportedModulesResult {
        imported: loader.imported_meta,
        sources: loader.sources,
        import_graph: loader.import_graph,
        diagnostics,
    }
}

pub(crate) fn merge_imported_declarations(program: &mut Program, imported: Vec<Program>) {
    let mut imported_constants = Vec::new();
    let mut imported_types = Vec::new();
    let mut imported_structs = Vec::new();
    let mut imported_variables = Vec::new();
    let mut imported_procedures = Vec::new();
    let mut imported_functions = Vec::new();
    for module in imported {
        imported_constants.extend(module.constants);
        imported_types.extend(module.type_declarations);
        imported_structs.extend(module.struct_declarations);
        imported_variables.extend(module.variables);
        imported_procedures.extend(module.procedures);
        imported_functions.extend(module.functions);
    }
    imported_constants.append(&mut program.constants);
    imported_types.append(&mut program.type_declarations);
    imported_structs.append(&mut program.struct_declarations);
    imported_variables.append(&mut program.variables);
    imported_procedures.append(&mut program.procedures);
    imported_functions.append(&mut program.functions);
    program.constants = imported_constants;
    program.type_declarations = imported_types;
    program.struct_declarations = imported_structs;
    program.variables = imported_variables;
    program.procedures = imported_procedures;
    program.functions = imported_functions;
    program.imports.clear();
}

pub(crate) fn file_imports_target(
    importer_path: &Path,
    importer_text: &str,
    target_canonical: &Path,
) -> bool {
    let lexed = Lexer::new(importer_text).tokenize_recovering();
    let imports = scan_imports(&lexed.tokens);
    let base = importer_path.parent().unwrap_or(Path::new("."));
    imports.iter().any(|declaration| {
        let candidate = PathBuf::from(&declaration.path);
        let resolved = if candidate.is_absolute() {
            candidate
        } else {
            base.join(candidate)
        };
        fs::canonicalize(&resolved).is_ok_and(|canonical| canonical == target_canonical)
    })
}
