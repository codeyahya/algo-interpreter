use crate::ast::{ImportDeclaration, Program};
use crate::diagnostics::Diagnostic;
use crate::lexer::Lexer;
use crate::parser::Parser;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct SourceFile {
    pub id: u32,
    pub path: PathBuf,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct LoadedProgram {
    pub program: Program,
    pub sources: Vec<SourceFile>,
    pub import_graph: Vec<(PathBuf, PathBuf)>,
}

struct Loader {
    sources: Vec<SourceFile>,
    active: Vec<PathBuf>,
    loaded: HashSet<PathBuf>,
    imported: Vec<Program>,
    import_graph: Vec<(PathBuf, PathBuf)>,
}

impl Loader {
    fn new() -> Self {
        Self {
            sources: Vec::new(),
            active: Vec::new(),
            loaded: HashSet::new(),
            imported: Vec::new(),
            import_graph: Vec::new(),
        }
    }

    fn load(
        &mut self,
        requested: &Path,
        entry: bool,
        import: Option<(&ImportDeclaration, &Path)>,
    ) -> Result<Program, Diagnostic> {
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
        let text = fs::read_to_string(&canonical).map_err(|error| match import {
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
        })?;
        let id = self.sources.len() as u32;
        self.sources.push(SourceFile {
            id,
            path: canonical.clone(),
            text: text.clone(),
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
                canonical.parent().unwrap_or(Path::new(".")).join(target)
            };
            if let Ok(target) = fs::canonicalize(&resolved) {
                self.import_graph.push((canonical.clone(), target));
            }
            self.load(&resolved, false, Some((declaration, &canonical)))?;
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
        self.loaded.insert(canonical);
        if !entry {
            self.imported.push(parsed.clone());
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
    let mut loader = Loader::new();
    let entry = loader.load(path, true, None)?;
    let mut merged = entry.clone();
    // Imported declarations must be visible before entry declarations so preserve dependency order.
    let mut imported_constants = Vec::new();
    let mut imported_types = Vec::new();
    let mut imported_structs = Vec::new();
    let mut imported_variables = Vec::new();
    let mut imported_procedures = Vec::new();
    let mut imported_functions = Vec::new();
    for module in loader.imported {
        imported_constants.extend(module.constants);
        imported_types.extend(module.type_declarations);
        imported_structs.extend(module.struct_declarations);
        imported_variables.extend(module.variables);
        imported_procedures.extend(module.procedures);
        imported_functions.extend(module.functions);
    }
    // The entry clone currently contains only its own declarations; prepend dependencies.
    imported_constants.append(&mut merged.constants);
    imported_types.append(&mut merged.type_declarations);
    imported_structs.append(&mut merged.struct_declarations);
    imported_variables.append(&mut merged.variables);
    imported_procedures.append(&mut merged.procedures);
    imported_functions.append(&mut merged.functions);
    merged.constants = imported_constants;
    merged.type_declarations = imported_types;
    merged.struct_declarations = imported_structs;
    merged.variables = imported_variables;
    merged.procedures = imported_procedures;
    merged.functions = imported_functions;
    merged.imports.clear();
    Ok(LoadedProgram {
        program: merged,
        sources: loader.sources,
        import_graph: loader.import_graph,
    })
}
