//! Current-document symbol navigation and language-intelligence helpers.
//!
//! This index is built from lexer tokens and the recoverable AST. It is never used for
//! execution or semantic validation; semantic diagnostics remain owned by `semantic`.

use crate::{
    ast, builtins,
    interpreter::NativeManifestEntry,
    lexer::{KEYWORDS, Lexer, Span, Token, TokenKind},
    modules::{ImportedModuleData, NativeLibrary, SourceFile},
    parser::Parser,
    source_positions::{LineIndex, SourcePosition},
    types::DeclaredType,
};
use lsp_types::{Position, Url};
use serde_json::{Value, json};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Variable,
    Constant,
    Parameter,
    Type,
    Procedure,
    Function,
}

#[derive(Debug, Clone)]
struct Symbol {
    name: String,
    kind: Kind,
    detail: String,
    span: Span,
    source_index: Option<usize>,
    scope: Option<(usize, usize)>,
    signature: Option<Signature>,
    doc: Option<String>,
}

#[derive(Debug, Clone)]
struct Signature {
    label: String,
    parameters: Vec<String>,
}

struct ExternalSource {
    uri: Option<String>,
    line_index: LineIndex,
}

pub(super) struct Index<'a> {
    source: &'a str,
    line_index: LineIndex,
    tokens: Vec<Token>,
    symbols: Vec<Symbol>,
    external_sources: Vec<ExternalSource>,
    function_regions: Vec<(String, usize, usize)>,
    reliable: bool,
}

impl<'a> Index<'a> {
    #[cfg(test)]
    #[allow(dead_code)]
    pub(super) fn new(source: &'a str) -> Self {
        Self::with_context(source, &[], &[], &[], false, &[])
    }

    pub(super) fn with_context(
        source: &'a str,
        imported: &[ImportedModuleData],
        sources: &[SourceFile],
        native_libraries: &[NativeLibrary],
        allow_fragment: bool,
        active_natives: &[NativeManifestEntry],
    ) -> Self {
        let lexed = Lexer::new(source).tokenize_recovering();
        let tokens = lexed.tokens.clone();
        let imported_programs: Vec<ast::Program> =
            imported.iter().map(|item| item.program.clone()).collect();
        let (program, reliable) = if !lexed.diagnostics.is_empty() {
            (
                ast::Program {
                    name: String::new(),
                    imports: Vec::new(),
                    constants: Vec::new(),
                    type_declarations: Vec::new(),
                    struct_declarations: Vec::new(),
                    variables: Vec::new(),
                    procedures: Vec::new(),
                    functions: Vec::new(),
                    statements: Vec::new(),
                },
                false,
            )
        } else {
            let parser = Parser::new(lexed.tokens).with_known_types(&imported_programs);
            let parsed = if allow_fragment {
                parser.parse_module_recovering()
            } else {
                parser.parse_recovering()
            };
            let reliable = parsed.diagnostics.is_empty();
            // The partial AST is intentionally used for editor discovery only. It cannot escape
            // this module or enter interpretation.
            (parsed.program().clone(), reliable)
        };
        let mut this = Self {
            source,
            line_index: LineIndex::new(source),
            tokens,
            symbols: Vec::new(),
            external_sources: Vec::new(),
            function_regions: Vec::new(),
            reliable,
        };
        let source_text_by_id: HashMap<u32, &SourceFile> =
            sources.iter().map(|file| (file.id, file)).collect();
        for module in imported {
            let ext_idx = this.external_sources.len() + 1;
            let uri = if module.is_virtual {
                None
            } else {
                Url::from_file_path(&module.path)
                    .ok()
                    .map(|u| u.to_string())
            };
            let line_index = source_text_by_id
                .get(&module.source_id)
                .map(|file| LineIndex::new(&file.text))
                .unwrap_or_else(|| LineIndex::new(""));
            this.external_sources
                .push(ExternalSource { uri, line_index });
            if !native_libraries
                .iter()
                .any(|library| library.path == module.path)
            {
                this.index_imported_program(&module.program, ext_idx);
            }
        }
        for library in native_libraries {
            let Some(ext_idx) = imported
                .iter()
                .position(|module| module.path == library.path)
                .map(|index| index + 1)
            else {
                continue;
            };
            for declaration in &library.header.declarations {
                let (name, kind, detail, span, signature, doc) = match declaration {
                    crate::algoxh::Declaration::Type(item) => (
                        &item.name,
                        Kind::Type,
                        format!("native type {}", item.name),
                        item.span,
                        None,
                        item.documentation.clone(),
                    ),
                    crate::algoxh::Declaration::Constant(item) => (
                        &item.name,
                        Kind::Constant,
                        format!("{} constant", algoxh_type_text(&item.ty)),
                        item.span,
                        None,
                        item.documentation.clone(),
                    ),
                    crate::algoxh::Declaration::Function(item) => {
                        let params = item
                            .parameters
                            .iter()
                            .map(|p| format!("{}: {}", p.name, algoxh_type_text(&p.ty)))
                            .collect::<Vec<_>>();
                        let label = format!(
                            "Function {}({}): {}",
                            item.name,
                            params.join(", "),
                            algoxh_type_text(&item.return_type)
                        );
                        (
                            &item.name,
                            Kind::Function,
                            label.clone(),
                            item.span,
                            Some(Signature {
                                label,
                                parameters: params,
                            }),
                            item.documentation.clone(),
                        )
                    }
                    crate::algoxh::Declaration::Procedure(item) => {
                        let params = item
                            .parameters
                            .iter()
                            .map(|p| format!("{}: {}", p.name, algoxh_type_text(&p.ty)))
                            .collect::<Vec<_>>();
                        let label = format!("Procedure {}({})", item.name, params.join(", "));
                        (
                            &item.name,
                            Kind::Procedure,
                            label.clone(),
                            item.span,
                            Some(Signature {
                                label,
                                parameters: params,
                            }),
                            item.documentation.clone(),
                        )
                    }
                };
                this.symbols.push(Symbol {
                    name: name.clone(),
                    kind,
                    detail,
                    span,
                    source_index: Some(ext_idx),
                    scope: None,
                    signature,
                    doc,
                });
            }
        }
        this.index_program(&program);
        this.index_native_entries(active_natives);
        this
    }

    fn index_imported_program(&mut self, program: &ast::Program, ext_idx: usize) {
        for constant in &program.constants {
            self.symbols.push(Symbol {
                name: constant.name.clone(),
                kind: Kind::Constant,
                detail: "imported constant".into(),
                span: constant.span,
                source_index: Some(ext_idx),
                scope: None,
                signature: None,
                doc: None,
            });
        }
        for declaration in &program.variables {
            for name in &declaration.names {
                self.symbols.push(Symbol {
                    name: name.name.clone(),
                    kind: Kind::Variable,
                    detail: type_text(&declaration.type_name),
                    span: name.span,
                    source_index: Some(ext_idx),
                    scope: None,
                    signature: None,
                    doc: None,
                });
            }
        }
        for declaration in &program.type_declarations {
            self.symbols.push(Symbol {
                name: declaration.name.clone(),
                kind: Kind::Type,
                detail: format!("type: tableau de {}", declaration.array_type.element_type),
                span: declaration.span,
                source_index: Some(ext_idx),
                scope: None,
                signature: None,
                doc: None,
            });
        }
        for declaration in &program.struct_declarations {
            let fields = declaration
                .fields
                .iter()
                .map(|f| format!("{}: {}", f.name, type_text(&f.type_name)))
                .collect::<Vec<_>>()
                .join(", ");
            self.symbols.push(Symbol {
                name: declaration.name.clone(),
                kind: Kind::Type,
                detail: if fields.is_empty() {
                    "structure type".into()
                } else {
                    format!("Struct {{ {fields} }}")
                },
                span: declaration.span,
                source_index: Some(ext_idx),
                scope: None,
                signature: None,
                doc: None,
            });
        }
        for procedure in &program.procedures {
            let params_label: Vec<String> = procedure
                .parameters
                .iter()
                .map(|p| format!("{}: {}", p.name, type_text(&p.type_name)))
                .collect();
            let label = format!("Procedure {}({})", procedure.name, params_label.join(", "));
            self.symbols.push(Symbol {
                name: procedure.name.clone(),
                kind: Kind::Procedure,
                detail: label.clone(),
                span: procedure.span,
                source_index: Some(ext_idx),
                scope: None,
                signature: Some(Signature {
                    label,
                    parameters: params_label,
                }),
                doc: None,
            });
        }
        for function in &program.functions {
            let params_label: Vec<String> = function
                .parameters
                .iter()
                .map(|p| format!("{}: {}", p.name, type_text(&p.type_name)))
                .collect();
            let label = format!(
                "Fonction {}({}): {}",
                function.name,
                params_label.join(", "),
                type_text(&function.return_type)
            );
            self.symbols.push(Symbol {
                name: function.name.clone(),
                kind: Kind::Function,
                detail: label.clone(),
                span: function.span,
                source_index: Some(ext_idx),
                scope: None,
                signature: Some(Signature {
                    label,
                    parameters: params_label,
                }),
                doc: None,
            });
        }
    }

    fn index_native_entries(&mut self, entries: &[NativeManifestEntry]) {
        for entry in entries {
            let label = entry.display_signature();
            let kind = if entry.signature.return_type.is_some() {
                Kind::Function
            } else {
                Kind::Procedure
            };
            self.symbols.push(Symbol {
                name: entry.signature.name.clone(),
                kind,
                detail: label.clone(),
                span: Span::new(0, 0),
                source_index: None,
                scope: None,
                signature: Some(Signature {
                    label,
                    parameters: entry.parameter_labels(),
                }),
                doc: entry.doc.clone(),
            });
        }
    }

    fn index_program(&mut self, program: &ast::Program) {
        for constant in &program.constants {
            self.symbols.push(Symbol {
                name: constant.name.clone(),
                kind: Kind::Constant,
                detail: format!("constant = {}", expression_text(&constant.value)),
                span: constant.span,
                source_index: Some(0),
                scope: None,
                signature: None,
                doc: None,
            });
        }
        for declaration in &program.variables {
            for name in &declaration.names {
                self.symbols.push(Symbol {
                    name: name.name.clone(),
                    kind: Kind::Variable,
                    detail: type_text(&declaration.type_name),
                    span: name.span,
                    source_index: Some(0),
                    scope: None,
                    signature: None,
                    doc: None,
                });
            }
        }
        for declaration in &program.type_declarations {
            self.symbols.push(Symbol {
                name: declaration.name.clone(),
                kind: Kind::Type,
                detail: format!("type: tableau de {}", declaration.array_type.element_type),
                span: declaration.span,
                source_index: Some(0),
                scope: None,
                signature: None,
                doc: None,
            });
        }
        for declaration in &program.struct_declarations {
            let fields = declaration
                .fields
                .iter()
                .map(|f| format!("{}: {}", f.name, type_text(&f.type_name)))
                .collect::<Vec<_>>()
                .join(", ");
            self.symbols.push(Symbol {
                name: declaration.name.clone(),
                kind: Kind::Type,
                detail: if fields.is_empty() {
                    "structure type".into()
                } else {
                    format!("Struct {{ {fields} }}")
                },
                span: declaration.span,
                source_index: Some(0),
                scope: None,
                signature: None,
                doc: None,
            });
        }

        let mut owners = Vec::new();
        for procedure in &program.procedures {
            owners.push((
                procedure.span.start,
                procedure.name.clone(),
                procedure
                    .parameters
                    .iter()
                    .map(|p| (p.name.clone(), type_text(&p.type_name), p.span))
                    .collect::<Vec<_>>(),
                procedure
                    .local_variables
                    .iter()
                    .flat_map(|v| {
                        v.names
                            .iter()
                            .map(move |n| (n.name.clone(), type_text(&v.type_name), n.span))
                    })
                    .collect::<Vec<_>>(),
                procedure.body.clone(),
                true,
                None,
            ));
        }
        for function in &program.functions {
            owners.push((
                function.span.start,
                function.name.clone(),
                function
                    .parameters
                    .iter()
                    .map(|p| (p.name.clone(), type_text(&p.type_name), p.span))
                    .collect::<Vec<_>>(),
                function
                    .local_variables
                    .iter()
                    .flat_map(|v| {
                        v.names
                            .iter()
                            .map(move |n| (n.name.clone(), type_text(&v.type_name), n.span))
                    })
                    .collect::<Vec<_>>(),
                function.body.clone(),
                false,
                Some(type_text(&function.return_type)),
            ));
        }
        owners.sort_by_key(|owner| owner.0);
        for (start, name, params, locals, body, is_procedure, result) in owners {
            let (name_span, scope) = self.declaration_region(start, &name);
            if !is_procedure {
                self.function_regions.push((name.clone(), scope.0, scope.1));
            }
            let params_label = params
                .iter()
                .map(|(name, ty, _)| format!("{name}: {ty}"))
                .collect::<Vec<_>>();
            let label = format!(
                "{} {}({}){}",
                if is_procedure {
                    "Procedure"
                } else {
                    "Fonction"
                },
                name,
                params_label.join(", "),
                result
                    .as_ref()
                    .map(|ty| format!(": {ty}"))
                    .unwrap_or_default()
            );
            let signature = Signature {
                label,
                parameters: params
                    .iter()
                    .map(|(name, ty, _)| format!("{name}: {ty}"))
                    .collect(),
            };
            self.symbols.push(Symbol {
                name: name.clone(),
                kind: if is_procedure {
                    Kind::Procedure
                } else {
                    Kind::Function
                },
                detail: signature.label.clone(),
                span: name_span,
                source_index: Some(0),
                scope: None,
                signature: Some(signature),
                doc: None,
            });
            for (param, ty, span) in params {
                self.symbols.push(Symbol {
                    name: param,
                    kind: Kind::Parameter,
                    detail: ty,
                    span,
                    source_index: Some(0),
                    scope: Some(scope),
                    signature: None,
                    doc: None,
                });
            }
            for (local, ty, span) in locals {
                self.symbols.push(Symbol {
                    name: local,
                    kind: Kind::Variable,
                    detail: ty,
                    span,
                    source_index: Some(0),
                    scope: Some(scope),
                    signature: None,
                    doc: None,
                });
            }
            self.index_for_loops(&body, Some(scope));
        }
        self.index_for_loops(&program.statements, None);
    }

    fn index_for_loops(&mut self, statements: &[ast::Statement], owner: Option<(usize, usize)>) {
        for statement in statements {
            match statement {
                ast::Statement::ForStatement {
                    variable,
                    body,
                    span,
                    ..
                } => {
                    if let Some(index) = self
                        .tokens
                        .iter()
                        .position(|token| token.span.start == span.start)
                    {
                        if let Some(name) = self.tokens.get(index + 1).filter(|token| {
                            token.kind == TokenKind::Identifier && token.text == *variable
                        }) {
                            let mut depth = 1usize;
                            let mut end = owner.map(|(_, end)| end).unwrap_or(self.source.len());
                            for token in self.tokens.iter().skip(index + 2) {
                                if token.text.eq_ignore_ascii_case("Pour") {
                                    depth += 1;
                                } else if token.text.eq_ignore_ascii_case("FinPour") {
                                    depth -= 1;
                                    if depth == 0 {
                                        end = token.span.end;
                                        break;
                                    }
                                }
                            }
                            self.symbols.push(Symbol {
                                name: variable.clone(),
                                kind: Kind::Variable,
                                detail: "entier (loop variable)".into(),
                                span: name.span,
                                source_index: Some(0),
                                scope: Some((span.start, end)),
                                signature: None,
                                doc: None,
                            });
                        }
                    }
                    self.index_for_loops(body, owner);
                }
                ast::Statement::IfStatement {
                    then_body,
                    else_body,
                    ..
                } => {
                    self.index_for_loops(then_body, owner);
                    self.index_for_loops(else_body, owner);
                }
                ast::Statement::Selection {
                    cases, else_body, ..
                } => {
                    for case in cases {
                        self.index_for_loops(&case.body, owner);
                    }
                    self.index_for_loops(else_body, owner);
                }
                ast::Statement::TryCatch {
                    try_body,
                    catch_body,
                    finally_body,
                    ..
                } => {
                    self.index_for_loops(try_body, owner);
                    if let Some(body) = catch_body {
                        self.index_for_loops(body, owner);
                    }
                    if let Some(body) = finally_body {
                        self.index_for_loops(body, owner);
                    }
                }
                ast::Statement::WhileStatement { body, .. }
                | ast::Statement::RepeatUntilStatement { body, .. } => {
                    self.index_for_loops(body, owner)
                }
                _ => {}
            }
        }
    }

    fn declaration_region(&self, start: usize, name: &str) -> (Span, (usize, usize)) {
        let start_index = self
            .tokens
            .iter()
            .position(|token| token.span.start == start)
            .unwrap_or(0);
        let name_span = self
            .tokens
            .iter()
            .skip(start_index + 1)
            .take(4)
            .find(|token| token.kind == TokenKind::Identifier && token.text == name)
            .map(|token| token.span)
            .unwrap_or(self.tokens[start_index].span);
        let body_start = self
            .tokens
            .iter()
            .enumerate()
            .skip(start_index + 1)
            .find(|(_, token)| token.text.eq_ignore_ascii_case("Debut"))
            .map(|(i, _)| i);
        let end = body_start
            .and_then(|body| {
                self.tokens
                    .iter()
                    .skip(body + 1)
                    .find(|token| {
                        ["Fin", "FinProcedure", "FinFonction"]
                            .iter()
                            .any(|end| token.text.eq_ignore_ascii_case(end))
                    })
                    .map(|token| token.span.end)
            })
            .unwrap_or(self.source.len());
        (name_span, (start, end))
    }

    pub(super) fn completion(&self, position: Position) -> Value {
        let byte = self.byte(position);
        let token = self.token_at_or_before(byte).filter(|token| {
            self.line_index.byte_to_position(token.span.start).line == position.line as usize
        });
        let prefix = token
            .filter(|token| {
                token.kind == TokenKind::Identifier
                    && token.span.start <= byte
                    && byte <= token.span.end
            })
            .map(|token| self.source[token.span.start..byte.min(token.span.end)].to_owned())
            .unwrap_or_default();
        let same_line = self
            .tokens
            .iter()
            .filter(|token| {
                token.span.end <= byte
                    && self.line_index.byte_to_position(token.span.start).line
                        == position.line as usize
            })
            .collect::<Vec<_>>();
        let type_context = same_line.last().is_some_and(|last| {
            last.kind == TokenKind::Colon
                || (last.kind == TokenKind::Identifier
                    && same_line
                        .iter()
                        .rev()
                        .nth(1)
                        .is_some_and(|before| before.kind == TokenKind::Colon))
        });
        let mut items = Vec::new();
        let mut seen = std::collections::HashSet::new();
        if type_context {
            for ty in [
                "entier",
                "reel",
                "chaine",
                "caractere",
                "booleen",
                "tableau",
                "Fichier",
            ] {
                push_item(
                    &mut items,
                    &mut seen,
                    ty,
                    7,
                    "built-in type",
                    &prefix,
                    false,
                    None,
                );
            }
            for symbol in self
                .symbols
                .iter()
                .filter(|symbol| symbol.kind == Kind::Type && visible(symbol, byte))
            {
                push_item(
                    &mut items,
                    &mut seen,
                    &symbol.name,
                    7,
                    &symbol.detail,
                    &prefix,
                    false,
                    symbol.doc.as_deref(),
                );
            }
            return json!({"isIncomplete": false, "items": items});
        }
        for keyword in KEYWORDS {
            push_item(
                &mut items,
                &mut seen,
                keyword_label(keyword),
                14,
                "Algo keyword",
                &prefix,
                false,
                None,
            );
        }
        for ty in [
            "entier",
            "reel",
            "chaine",
            "caractere",
            "booleen",
            "tableau",
            "Fichier",
        ] {
            push_item(
                &mut items,
                &mut seen,
                ty,
                7,
                "built-in type",
                &prefix,
                false,
                None,
            );
        }
        for symbol in self.visible_symbols(byte) {
            let kind = match symbol.kind {
                Kind::Variable | Kind::Parameter => 6,
                Kind::Constant => 21,
                Kind::Type => 7,
                Kind::Procedure => 3,
                Kind::Function => 3,
            };
            push_item(
                &mut items,
                &mut seen,
                &symbol.name,
                kind,
                &symbol.detail,
                &prefix,
                symbol.kind != Kind::Type,
                symbol.doc.as_deref(),
            );
        }
        for builtin in builtin_names() {
            if !builtins::is_builtin(builtin) {
                continue;
            }
            if !self
                .symbols
                .iter()
                .any(|symbol| symbol.name == *builtin && symbol.kind == Kind::Function)
            {
                push_item(
                    &mut items,
                    &mut seen,
                    builtin,
                    3,
                    &builtin_signature(builtin)
                        .map(|signature| signature.label)
                        .unwrap_or_else(|| "built-in function".into()),
                    &prefix,
                    false,
                    None,
                );
            }
        }
        json!({"isIncomplete": false, "items": items})
    }

    pub(super) fn hover(&self, position: Position) -> Option<Value> {
        if !self.reliable {
            return None;
        }
        let byte = self.byte(position);
        let token = self.token_at(byte)?;
        if token.kind != TokenKind::Identifier {
            return builtin_type_hover(token, self.range(token.span));
        }
        if let Some(symbol) = self.resolve(token) {
            let mut contents = symbol
                .signature
                .as_ref()
                .map(|s| format!("```algo\n{}\n```", s.label))
                .unwrap_or_else(|| format!("```algo\n{}: {}\n```", symbol.name, symbol.detail));
            if let Some(doc) = symbol.doc.as_deref().filter(|d| !d.trim().is_empty()) {
                contents.push_str("\n\n");
                contents.push_str(doc);
            }
            return Some(
                json!({"contents": {"kind":"markdown", "value": contents}, "range": self.range(token.span)}),
            );
        }
        builtin_signature(&token.text).map(|signature| json!({"contents":{"kind":"markdown","value":format!("```algo\n{}\n```", signature.label)},"range":self.range(token.span)}))
    }

    pub(super) fn definition(&self, position: Position, uri: &str) -> Option<Value> {
        if !self.reliable {
            return None;
        }
        let token = self.token_at(self.byte(position))?;
        let symbol = self.resolve(token)?;
        let source_index = symbol.source_index?;
        if source_index == 0 {
            return Some(json!({"uri":uri,"range":self.range(symbol.span)}));
        }
        let external = self.external_sources.get(source_index - 1)?;
        let external_uri = external.uri.as_deref()?;
        let range = external.line_index.span_to_range(symbol.span);
        Some(json!({
            "uri": external_uri,
            "range": {
                "start": {"line": range.start.line, "character": range.start.character},
                "end": {"line": range.end.line, "character": range.end.character}
            }
        }))
    }

    pub(super) fn references(
        &self,
        position: Position,
        uri: &str,
        include_declaration: bool,
    ) -> Vec<Value> {
        if !self.reliable {
            return Vec::new();
        }
        let Some(token) = self.token_at(self.byte(position)) else {
            return Vec::new();
        };
        let Some(target) = self.resolve(token) else {
            return Vec::new();
        };
        let target_key = (
            target.name.clone(),
            target.kind,
            target.source_index,
            target.span.start,
        );
        let mut results = Vec::new();
        if include_declaration && target.source_index == Some(0) {
            results.push(json!({"uri":uri,"range":self.range(target.span)}));
        }
        for token in &self.tokens {
            if token.kind != TokenKind::Identifier
                || (target.source_index == Some(0) && token.span.start == target.span.start)
                || (if target.kind == Kind::Type {
                    !token.text.eq_ignore_ascii_case(&target.name)
                } else {
                    token.text != target.name
                })
            {
                continue;
            }
            if self.resolve(token).is_some_and(|symbol| {
                symbol.name == target_key.0
                    && symbol.kind == target_key.1
                    && symbol.source_index == target_key.2
                    && symbol.span.start == target_key.3
            }) {
                results.push(json!({"uri":uri,"range":self.range(token.span)}));
            }
        }
        results
    }

    pub(super) fn signature_help(&self, position: Position) -> Option<Value> {
        let byte = self.byte(position);
        let mut stack: Vec<(String, usize)> = Vec::new();
        let mut bracket_depth = 0usize;
        for token in self
            .tokens
            .iter()
            .take_while(|token| token.span.start < byte)
        {
            match token.kind {
                TokenKind::LeftParen => {
                    let name = self
                        .tokens
                        .iter()
                        .rev()
                        .find(|candidate| {
                            candidate.span.end <= token.span.start
                                && candidate.kind != TokenKind::Newline
                        })
                        .filter(|candidate| {
                            candidate.kind == TokenKind::Identifier
                                || candidate.kind == TokenKind::Keyword
                        })
                        .map(|candidate| candidate.text.clone())
                        .unwrap_or_default();
                    stack.push((name, 0));
                }
                TokenKind::RightParen => {
                    stack.pop();
                }
                TokenKind::LeftBracket => bracket_depth += 1,
                TokenKind::RightBracket => bracket_depth = bracket_depth.saturating_sub(1),
                TokenKind::Comma if bracket_depth == 0 => {
                    if let Some((_, count)) = stack.last_mut() {
                        *count += 1;
                    }
                }
                _ => {}
            }
        }
        let (name, active) = stack.last()?;
        let user_signature = self
            .unique(self.symbols.iter().filter(|symbol| {
                symbol.source_index.is_some()
                    && symbol.name == *name
                    && matches!(symbol.kind, Kind::Function | Kind::Procedure)
            }))
            .or_else(|| {
                self.symbols.iter().find(|symbol| {
                    symbol.source_index.is_none()
                        && symbol.name.eq_ignore_ascii_case(name)
                        && matches!(symbol.kind, Kind::Function | Kind::Procedure)
                })
            })
            .and_then(|symbol| symbol.signature.clone());
        let signatures = user_signature
            .map(|signature| vec![signature])
            .or_else(|| builtin_signatures(name))?;
        let active_parameter = (*active).min(
            signatures
                .iter()
                .map(|signature| signature.parameters.len())
                .max()?
                .saturating_sub(1),
        );
        let signatures = signatures
            .into_iter()
            .map(|signature| {
                let parameters = signature
                    .parameters
                    .iter()
                    .map(|label| json!({"label":label}))
                    .collect::<Vec<_>>();
                json!({"label":signature.label,"parameters":parameters})
            })
            .collect::<Vec<_>>();
        Some(
            json!({"signatures":signatures,"activeSignature":0,"activeParameter":active_parameter}),
        )
    }

    fn visible_symbols(&self, byte: usize) -> Vec<&Symbol> {
        let mut result = Vec::new();
        for symbol in self.symbols.iter().rev() {
            if !visible(symbol, byte) {
                continue;
            }
            let same_namespace = |kind: Kind| match symbol.kind {
                Kind::Variable | Kind::Parameter | Kind::Constant => {
                    matches!(kind, Kind::Variable | Kind::Parameter | Kind::Constant)
                }
                Kind::Type => kind == Kind::Type,
                Kind::Function => kind == Kind::Function,
                Kind::Procedure => kind == Kind::Procedure,
            };
            if result.iter().any(|existing: &&Symbol| {
                let same_name = if symbol.kind == Kind::Type {
                    existing.name.eq_ignore_ascii_case(&symbol.name)
                } else {
                    existing.name == symbol.name
                };
                same_name && same_namespace(existing.kind)
            }) {
                continue;
            }
            result.push(symbol);
        }
        result
    }

    fn resolve(&self, token: &Token) -> Option<&Symbol> {
        if let Some(declaration) = self.symbols.iter().find(|symbol| {
            symbol.source_index == Some(0)
                && symbol.span.start == token.span.start
                && symbol.name == token.text
        }) {
            return Some(declaration);
        }
        let byte = token.span.start;
        let next = self.tokens.iter().find(|candidate| {
            candidate.span.start >= token.span.end && candidate.kind != TokenKind::Newline
        });
        if next.is_some_and(|candidate| candidate.kind == TokenKind::LeftParen) {
            return self
                .unique(self.symbols.iter().filter(|symbol| {
                    symbol.source_index.is_some()
                        && symbol.name == token.text
                        && matches!(symbol.kind, Kind::Function | Kind::Procedure)
                }))
                .or_else(|| {
                    self.symbols.iter().find(|symbol| {
                        symbol.source_index.is_none()
                            && symbol.name.eq_ignore_ascii_case(&token.text)
                            && matches!(symbol.kind, Kind::Function | Kind::Procedure)
                    })
                });
        }
        let previous = self.tokens.iter().rev().find(|candidate| {
            candidate.span.end <= token.span.start && candidate.kind != TokenKind::Newline
        });
        let next_is_colon = self
            .tokens
            .iter()
            .find(|candidate| {
                candidate.span.start >= token.span.end && candidate.kind != TokenKind::Newline
            })
            .is_some_and(|candidate| candidate.kind == TokenKind::Colon);
        let in_structure_fields = self
            .tokens
            .iter()
            .take_while(|candidate| candidate.span.start < token.span.start)
            .fold(false, |inside, candidate| {
                if candidate.text.eq_ignore_ascii_case("Struct") {
                    true
                } else if candidate.text.eq_ignore_ascii_case("FinStruct") {
                    false
                } else {
                    inside
                }
            });
        if in_structure_fields && next_is_colon {
            return None;
        }
        if previous.is_some_and(|candidate| {
            candidate.kind == TokenKind::Dot
                || candidate.text.eq_ignore_ascii_case("Algorithme")
                || candidate.text.eq_ignore_ascii_case("Importer")
        }) {
            return None;
        }
        if previous.is_some_and(|candidate| {
            candidate.kind == TokenKind::Colon || candidate.text.eq_ignore_ascii_case("de")
        }) {
            return self.unique(self.symbols.iter().filter(|symbol| {
                symbol.kind == Kind::Type && symbol.name.eq_ignore_ascii_case(&token.text)
            }));
        }
        let local_candidates = self.symbols.iter().filter(|symbol| {
            matches!(symbol.kind, Kind::Variable | Kind::Parameter)
                && symbol.name == token.text
                && symbol
                    .scope
                    .is_some_and(|(start, end)| start <= byte && byte <= end)
        });
        let innermost = local_candidates
            .clone()
            .map(|symbol| symbol.scope.map(|(start, _)| start).unwrap_or(0))
            .max();
        if let Some(innermost) = innermost {
            return self.unique(
                local_candidates.filter(|symbol| {
                    symbol.scope.map(|(start, _)| start).unwrap_or(0) == innermost
                }),
            );
        }
        self.unique(self.symbols.iter().filter(|symbol| {
            matches!(symbol.kind, Kind::Variable | Kind::Constant)
                && symbol.scope.is_none()
                && symbol.name == token.text
        }))
        .or_else(|| {
            let in_function = self
                .function_regions
                .iter()
                .any(|(name, start, end)| *name == token.text && *start <= byte && byte <= *end);
            in_function
                .then(|| {
                    self.unique(self.symbols.iter().filter(|symbol| {
                        symbol.kind == Kind::Function && symbol.name == token.text
                    }))
                })
                .flatten()
        })
    }

    fn unique<'b>(&'b self, mut symbols: impl Iterator<Item = &'b Symbol>) -> Option<&'b Symbol> {
        let first = symbols.next()?;
        if symbols.any(|symbol| {
            symbol.source_index != first.source_index || symbol.span.start != first.span.start
        }) {
            None
        } else {
            Some(first)
        }
    }

    fn byte(&self, position: Position) -> usize {
        self.line_index.position_to_byte(SourcePosition {
            line: position.line as usize,
            character: position.character as usize,
        })
    }
    fn token_at(&self, byte: usize) -> Option<&Token> {
        self.tokens
            .iter()
            .find(|token| token.span.start <= byte && byte < token.span.end)
    }
    fn token_at_or_before(&self, byte: usize) -> Option<&Token> {
        self.token_at(byte).or_else(|| {
            self.tokens
                .iter()
                .rev()
                .find(|token| token.span.end <= byte && token.kind != TokenKind::Newline)
        })
    }
    fn range(&self, span: Span) -> Value {
        let range = self.line_index.span_to_range(span);
        json!({"start":{"line":range.start.line,"character":range.start.character},"end":{"line":range.end.line,"character":range.end.character}})
    }
}

fn visible(symbol: &Symbol, byte: usize) -> bool {
    symbol
        .scope
        .is_none_or(|(start, end)| start <= byte && byte <= end)
}

fn keyword_label(keyword: &str) -> &'static str {
    match keyword {
        "ALGORITHME" => "Algorithme",
        "TYPES" => "Types",
        "VARIABLES" => "Variables",
        "DEBUT" => "Debut",
        "FIN" => "Fin",
        "SI" => "Si",
        "ALORS" => "Alors",
        "SINON" => "Sinon",
        "FINSI" => "FinSi",
        "POUR" => "Pour",
        "FAIRE" => "Faire",
        "TABLEAU" => "tableau",
        "FINPOUR" => "FinPour",
        "TANTQUE" => "TantQue",
        "FINTANTQUE" => "FinTantQue",
        "REPETER" => "Repeter",
        "JUSQUA" => "Jusqua",
        "JUSQU'A" => "Jusqu'a",
        "ECRIRE" => "Ecrire",
        "LIRE" => "Lire",
        "VRAI" => "vrai",
        "FAUX" => "faux",
        "DIV" => "div",
        "MOD" => "mod",
        "ET" => "et",
        "OU" => "ou",
        "NON" => "non",
        "ENTIER" => "entier",
        "REEL" => "reel",
        "CHAINE" => "chaine",
        "BOOLEEN" => "booleen",
        "CARACTERE" => "caractere",
        "FICHIER" => "Fichier",
        "BINAIRE" => "binaire",
        "STRUCT" => "Struct",
        "FINSTRUCT" => "FinStruct",
        "OUVRIR" => "Ouvrir",
        "FERMER" => "Fermer",
        "EOF" => "EOF",
        "LIRE_LIGNE" => "lire_ligne",
        "PROCEDURE" => "Procedure",
        "FONCTION" => "Fonction",
        "FINPROCEDURE" => "FinProcedure",
        "FINFONCTION" => "FinFonction",
        "VAR" => "var",
        "CONSTANTES" => "Constantes",
        "SELON" => "Selon",
        "FINSELON" => "FinSelon",
        "IMPORTER" => "Importer",
        "ESSAYER" => "Essayer",
        "ATTRAPER" => "Attraper",
        "FINALEMENT" => "Finalement",
        "FINESSAYER" => "FinEssayer",
        _ => "",
    }
}

fn builtin_type_hover(token: &Token, range: Value) -> Option<Value> {
    let detail = match token.text.to_ascii_lowercase().as_str() {
        "entier" => "entier (integer)",
        "reel" => "reel (real)",
        "chaine" => "chaine (string)",
        "caractere" => "caractere (character)",
        "booleen" => "booleen (boolean)",
        "tableau" => "tableau (fixed-size array)",
        "fichier" => "Fichier (file type)",
        _ => return None,
    };
    Some(
        json!({"contents":{"kind":"markdown","value":format!("```algo\n{detail}\n```")},"range":range}),
    )
}

fn push_item(
    items: &mut Vec<Value>,
    seen: &mut std::collections::HashSet<String>,
    name: &str,
    kind: u32,
    detail: &str,
    prefix: &str,
    case_sensitive: bool,
    documentation: Option<&str>,
) {
    let matches = if case_sensitive {
        name.starts_with(prefix)
    } else {
        name.to_ascii_lowercase()
            .starts_with(&prefix.to_ascii_lowercase())
    };
    if matches && seen.insert(name.to_owned()) {
        items.push(json!({"label":name,"kind":kind,"detail":detail,"documentation":documentation}));
    }
}

fn algoxh_type_text(ty: &crate::algoxh::Type) -> String {
    match ty {
        crate::algoxh::Type::String => "chaine".into(),
        crate::algoxh::Type::Int => "entier".into(),
        crate::algoxh::Type::Float => "reel".into(),
        crate::algoxh::Type::Double => "double".into(),
        crate::algoxh::Type::Boolean => "booleen".into(),
        crate::algoxh::Type::Character => "caractere".into(),
        crate::algoxh::Type::Custom(name) => name.clone(),
    }
}

fn type_text(ty: &DeclaredType) -> String {
    match ty {
        DeclaredType::Simple(simple) => simple.to_string(),
        DeclaredType::Array(array) => format!("tableau de {}", array.element_type),
        DeclaredType::Struct(name) => name.clone(),
        DeclaredType::TextFile => "Fichier texte".into(),
        DeclaredType::BinaryFile(name) => format!("Fichier binaire de {name}"),
    }
}

fn expression_text(expression: &ast::Expression) -> String {
    match expression {
        ast::Expression::Integer(value) => value.to_string(),
        ast::Expression::Real(value) => value.to_string(),
        ast::Expression::String(value) => format!("\"{value}\""),
        ast::Expression::Character(value) => format!("'{value}'"),
        ast::Expression::Boolean(value) => value.to_string(),
        ast::Expression::Variable { name, .. } => name.clone(),
        ast::Expression::Call { name, .. } => format!("{name}(...)"),
        ast::Expression::ArrayAccess { name, .. } => format!("{name}[...]"),
        ast::Expression::StructField { name, field, .. } => format!("{name}.{field}"),
        ast::Expression::ArrayElementField { name, field, .. } => format!("{name}[...].{field}"),
        ast::Expression::Unary { .. } | ast::Expression::Binary { .. } => "expression".into(),
        ast::Expression::EOF { file, .. } => format!("EOF({file})"),
    }
}

fn builtin_names() -> &'static [&'static str] {
    &[
        "long",
        "copy",
        "position",
        "majus",
        "minus",
        "asc",
        "ascii",
        "car",
        "efface",
        "insert",
        "abs",
        "racine",
        "arrondi",
        "entier",
        "convch",
        "min",
        "max",
        "plancher",
        "plafond",
        "tronc",
        "frac",
        "modulo",
        "signe",
        "pgcd",
        "ppcm",
        "sin",
        "cos",
        "tan",
        "arcsin",
        "arccos",
        "arctan",
        "ln",
        "log",
        "exp",
        "hypot",
        "pi",
        "alea",
        "taille",
        "borneinf",
        "bornesup",
        "somme",
        "moyenne",
        "minimum",
        "maximum",
        "inverser",
        "trier",
        "trim",
        "ltrim",
        "rtrim",
        "startswith",
        "endswith",
        "contains",
        "replace",
        "reverse",
        "repeat",
        "compchaine",
        "succ",
        "pred",
    ]
}

fn builtin_signature(name: &str) -> Option<Signature> {
    let key = name.to_ascii_lowercase();
    if !builtins::is_builtin(&key) {
        return None;
    }
    let (params, result): (&[&str], Option<&str>) = match key.as_str() {
        "long" => (&["s: chaine"], Some("entier")),
        "copy" => (
            &["s: chaine", "position: entier", "length: entier"],
            Some("chaine"),
        ),
        "position" => (&["needle: chaine", "source: chaine"], Some("entier")),
        "majus" => (&["s: chaine | caractere"], Some("chaine | caractere")),
        "minus" | "trim" | "ltrim" | "rtrim" | "reverse" => (&["s: chaine"], Some("chaine")),
        "ascii" | "asc" => (&["s: chaine | caractere"], Some("entier")),
        "car" => (&["code: entier"], Some("caractere")),
        "abs" => (&["x: numerique"], Some("numerique (same category)")),
        "racine" => (&["x: numerique"], Some("reel")),
        "arrondi" | "entier" | "plancher" | "plafond" | "tronc" => {
            (&["x: numerique"], Some("entier"))
        }
        "frac" => (&["x: numerique"], Some("reel")),
        "signe" => (&["x: numerique"], Some("entier")),
        "min" | "max" | "modulo" | "hypot" => {
            (&["a: numerique", "b: numerique"], Some("numerique"))
        }
        "pgcd" | "ppcm" => (&["a: entier", "b: entier"], Some("entier")),
        "sin" | "cos" | "tan" | "arcsin" | "arccos" | "arctan" | "ln" | "log" | "exp" => {
            (&["x: numerique"], Some("reel"))
        }
        "pi" => (&[], Some("reel")),
        "alea" => (&["first: entier", "last: entier"], Some("entier")),
        "taille" => (&["array: tableau"], Some("entier")),
        "somme" => (&["array: tableau numerique"], Some("entier | reel")),
        "moyenne" => (&["array: tableau numerique"], Some("reel")),
        "minimum" | "maximum" => (&["array: tableau comparable"], Some("element type")),
        "inverser" | "trier" => (&["array: tableau"], Some("tableau")),
        "borneinf" | "bornesup" => (
            &["array: tableau", "dimension: entier (optionnel)"],
            Some("entier"),
        ),
        "startswith" | "endswith" | "contains" => (&["a: chaine", "b: chaine"], Some("booleen")),
        "compchaine" => (&["a: chaine", "b: chaine"], Some("entier")),
        "replace" => (
            &["source: chaine", "target: chaine", "replacement: chaine"],
            Some("chaine"),
        ),
        "repeat" => (&["source: chaine", "count: entier"], Some("chaine")),
        "succ" | "pred" => (&["c: caractere"], Some("caractere")),
        "efface" => (
            &["destination: chaine", "position: entier", "length: entier"],
            None,
        ),
        "insert" => (
            &["value: chaine", "destination: chaine", "position: entier"],
            None,
        ),
        "convch" => (&["value: entier | reel | booleen"], Some("chaine")),
        _ => return None,
    };
    Some(Signature {
        label: format!(
            "{}({}){}",
            name,
            params.join(", "),
            result.map(|ty| format!(": {ty}")).unwrap_or_default()
        ),
        parameters: params.iter().map(|p| (*p).to_owned()).collect(),
    })
}

fn builtin_signatures(name: &str) -> Option<Vec<Signature>> {
    let primary = builtin_signature(name)?;
    if name.eq_ignore_ascii_case("convch") {
        return Some(vec![
            primary,
            Signature {
                label: "convch(value: entier | reel | booleen, destination: chaine)".into(),
                parameters: vec![
                    "value: entier | reel | booleen".into(),
                    "destination: chaine".into(),
                ],
            },
        ]);
    }
    Some(vec![primary])
}
