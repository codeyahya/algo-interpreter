//! Synchronous Language Server Protocol transport and document analysis.

use crate::{
    diagnostics::{
        Diagnostic as AlgoDiagnostic, DiagnosticPhase, DiagnosticSeverity as AlgoSeverity,
        RelatedInformation,
    },
    framework::{FrameworkConfigLayer, FrameworkEnvironment},
    interpreter::NativeManifestEntry,
    lexer::Lexer,
    modules::{self, ImportedModuleData, SourceFile},
    parser::Parser,
    semantic,
    source_positions::LineIndex,
};
use lsp_server::{Connection, Message, Notification, Response};
use lsp_types::{
    Diagnostic, DiagnosticRelatedInformation, DiagnosticSeverity, Location, NumberOrString,
    Position, PublishDiagnosticsParams, Range, TextDocumentSyncKind, Url,
};
use std::{collections::HashMap, fs, path::PathBuf};

mod intelligence;

#[derive(Debug, Clone)]
struct Document {
    text: String,
    version: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitStatus {
    Clean,
    Early,
}

/// Run the synchronous protocol loop on an established LSP connection.
pub fn run(connection: Connection) -> Result<ExitStatus, Box<dyn std::error::Error + Send + Sync>> {
    let mut documents: HashMap<Url, Document> = HashMap::new();
    let mut framework_config: Option<FrameworkConfigLayer> = None;
    let mut initialized = false;
    let mut shutdown = false;
    for message in &connection.receiver {
        match message {
            Message::Request(request) if request.method == "initialize" => {
                if initialized {
                    let response =
                        Response::new_err(request.id, -32600, "Already initialized".into());
                    connection.sender.send(response.into())?;
                    continue;
                }
                if let Some(options) = request.params.get("initializationOptions") {
                    let (layer, warnings) = FrameworkEnvironment::layer_from_lsp_options(options);
                    for warning in warnings {
                        log_warning(&connection, &warning)?;
                    }
                    let env = FrameworkEnvironment::from_layers(std::slice::from_ref(&layer));
                    for warning in env.warnings {
                        log_warning(&connection, &warning)?;
                    }
                    framework_config = Some(layer);
                }
                let capabilities = serde_json::json!({
                        "capabilities": {
                            "textDocumentSync": {"openClose": true, "change": 1},
                            "completionProvider": {"resolveProvider": false, "triggerCharacters": ["."]},
                            "hoverProvider": true,
                            "definitionProvider": true,
                            "referencesProvider": true,
                            "signatureHelpProvider": {"triggerCharacters": ["(", ","]}
                        },
                        "serverInfo": {"name": "algo-lsp", "version": env!("CARGO_PKG_VERSION")}
                });
                connection.initialize_finish(request.id, capabilities)?;
                initialized = true;
            }
            Message::Request(request) if request.method == "shutdown" => {
                shutdown = true;
                connection
                    .sender
                    .send(Response::new_ok(request.id, serde_json::Value::Null).into())?;
            }
            Message::Request(request) if request.method == "textDocument/completion" => {
                let params = request.params;
                let response =
                    intelligence_response(&documents, &framework_config, &params, "completion");
                connection
                    .sender
                    .send(Response::new_ok(request.id, response).into())?;
            }
            Message::Request(request) if request.method == "textDocument/hover" => {
                let params = request.params;
                let response =
                    intelligence_response(&documents, &framework_config, &params, "hover");
                connection
                    .sender
                    .send(Response::new_ok(request.id, response).into())?;
            }
            Message::Request(request) if request.method == "textDocument/definition" => {
                let params = request.params;
                let response =
                    intelligence_response(&documents, &framework_config, &params, "definition");
                connection
                    .sender
                    .send(Response::new_ok(request.id, response).into())?;
            }
            Message::Request(request) if request.method == "textDocument/references" => {
                let params = request.params;
                let response =
                    intelligence_response(&documents, &framework_config, &params, "references");
                connection
                    .sender
                    .send(Response::new_ok(request.id, response).into())?;
            }
            Message::Request(request) if request.method == "textDocument/signatureHelp" => {
                let params = request.params;
                let response =
                    intelligence_response(&documents, &framework_config, &params, "signatureHelp");
                connection
                    .sender
                    .send(Response::new_ok(request.id, response).into())?;
            }
            Message::Request(request) => {
                connection.sender.send(
                    Response::new_err(request.id, -32601, "Method not found".into()).into(),
                )?;
            }
            Message::Notification(notification)
                if notification.method == "workspace/didChangeConfiguration" =>
            {
                if let Some(settings) = notification.params.get("settings") {
                    let section = settings.get("algo").unwrap_or(settings);
                    let (layer, warnings) = FrameworkEnvironment::layer_from_lsp_options(section);
                    for warning in warnings {
                        log_warning(&connection, &warning)?;
                    }
                    let env = FrameworkEnvironment::from_layers(std::slice::from_ref(&layer));
                    for warning in env.warnings {
                        log_warning(&connection, &warning)?;
                    }
                    framework_config = Some(layer);
                    for (doc_uri, doc) in &documents {
                        publish(&connection, doc_uri, doc, &documents, &framework_config)?;
                    }
                }
            }
            Message::Notification(notification) if notification.method == "exit" => {
                return Ok(if shutdown {
                    ExitStatus::Clean
                } else {
                    ExitStatus::Early
                });
            }
            Message::Notification(notification)
                if notification.method == "textDocument/didOpen" =>
            {
                let params: lsp_types::DidOpenTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                let uri = params.text_document.uri;
                let document = Document {
                    text: params.text_document.text,
                    version: params.text_document.version,
                };
                documents.insert(uri.clone(), document);
                publish_affected(&connection, &uri, &documents, &framework_config)?;
            }
            Message::Notification(notification)
                if notification.method == "textDocument/didChange" =>
            {
                let params: lsp_types::DidChangeTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                let uri = params.text_document.uri;
                let mut changed = false;
                if let Some(document) = documents.get_mut(&uri) {
                    if params.text_document.version > document.version
                        && params
                            .content_changes
                            .iter()
                            .all(|change| change.range.is_none())
                    {
                        if let Some(change) = params.content_changes.last() {
                            document.text.clone_from(&change.text);
                            document.version = params.text_document.version;
                            changed = true;
                        }
                    }
                }
                if changed {
                    publish_affected(&connection, &uri, &documents, &framework_config)?;
                }
            }
            Message::Notification(notification)
                if notification.method == "textDocument/didClose" =>
            {
                let params: lsp_types::DidCloseTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                let uri = params.text_document.uri;
                documents.remove(&uri);
                publish_empty(&connection, uri.clone())?;
                publish_dependents(&connection, &uri, &documents, &framework_config)?;
            }
            Message::Notification(_) | Message::Response(_) => {}
        }
    }
    Ok(if shutdown {
        ExitStatus::Clean
    } else {
        ExitStatus::Early
    })
}

fn log_warning(
    connection: &Connection,
    message: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    connection.sender.send(
        Notification::new(
            "window/logMessage".into(),
            serde_json::json!({ "type": 2, "message": format!("algo-lsp: {message}") }),
        )
        .into(),
    )?;
    Ok(())
}

struct DocumentContext {
    imported: Vec<ImportedModuleData>,
    sources: Vec<SourceFile>,
    native_libraries: Vec<modules::NativeLibrary>,
    allow_fragment: bool,
    active_natives: Vec<NativeManifestEntry>,
    diagnostics: Vec<AlgoDiagnostic>,
}

fn resolve_document_context(
    uri: &Url,
    text: &str,
    documents: &HashMap<Url, Document>,
    framework_config: &Option<FrameworkConfigLayer>,
) -> DocumentContext {
    let lexed = Lexer::new(text).tokenize_recovering();
    if !lexed.diagnostics.is_empty() {
        return DocumentContext {
            imported: Vec::new(),
            sources: Vec::new(),
            native_libraries: Vec::new(),
            allow_fragment: false,
            active_natives: Vec::new(),
            diagnostics: lexed.diagnostics,
        };
    }
    let file_path = uri.to_file_path().ok();
    let mut lsp_layer = framework_config.clone().unwrap_or_default();
    if let Ok(executable) = std::env::current_exe()
        && let Some(resource_dir) = executable.parent()
    {
        lsp_layer.import_roots.push(resource_dir.to_path_buf());
    }
    let frameworks = FrameworkEnvironment::discover(file_path.as_deref(), Some(lsp_layer));
    let overrides = document_overrides(documents);
    let allow_fragment = is_imported_module(uri, &lexed.tokens, documents, &overrides, &frameworks);
    let loaded = modules::load_imported_modules(
        file_path.as_deref(),
        &lexed.tokens,
        &overrides,
        &frameworks,
    );
    let active_natives = frameworks.active_entries_for(file_path.as_deref(), &loaded.import_graph);
    let mut active_signatures: Vec<_> = active_natives
        .iter()
        .map(|entry| entry.signature.clone())
        .collect();
    active_signatures.extend(modules::native_signatures(&loaded.native_libraries));
    let imported_programs: Vec<_> = loaded
        .imported
        .iter()
        .map(|item| item.program.clone())
        .collect();
    let mut diagnostics = loaded.diagnostics;
    let parser = Parser::new(lexed.tokens).with_known_types(&imported_programs);
    let parsed = if allow_fragment {
        parser.parse_module_recovering()
    } else {
        parser.parse_recovering()
    };
    let mut program = match parsed.into_program() {
        Ok(program) => program,
        Err(parse_diagnostics) => {
            diagnostics.extend(parse_diagnostics);
            return DocumentContext {
                imported: loaded.imported,
                sources: loaded.sources,
                native_libraries: loaded.native_libraries,
                allow_fragment,
                active_natives,
                diagnostics,
            };
        }
    };
    let entry_imports = program.imports.clone();
    modules::merge_imported_declarations(&mut program, imported_programs);
    modules::install_native_types(&mut program, &loaded.native_libraries);
    let source_by_id: HashMap<u32, &SourceFile> =
        loaded.sources.iter().map(|file| (file.id, file)).collect();
    for diagnostic in semantic::analyze_with_native_signatures(&program, &active_signatures) {
        if diagnostic.span.source_id == 0 {
            diagnostics.push(diagnostic);
        } else if let Some(source) = source_by_id.get(&diagnostic.span.source_id) {
            let module_name = source
                .path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("module");
            let import_span = entry_imports
                .iter()
                .find(|imp| {
                    std::path::Path::new(&imp.path)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|name| name.eq_ignore_ascii_case(module_name))
                })
                .or_else(|| entry_imports.first())
                .map(|imp| imp.span)
                .unwrap_or_else(|| crate::lexer::Span::new(0, 0));
            let mut reported = AlgoDiagnostic::import(
                format!(
                    "Error in imported module '{}': {}",
                    module_name, diagnostic.message
                ),
                import_span,
            );
            if !source.is_virtual {
                reported = reported.with_related_information(RelatedInformation {
                    message: diagnostic.message.clone(),
                    span: diagnostic.span,
                    filename: Some(source.path.display().to_string()),
                });
            }
            diagnostics.push(reported);
        }
    }
    DocumentContext {
        imported: loaded.imported,
        sources: loaded.sources,
        native_libraries: loaded.native_libraries,
        allow_fragment,
        active_natives,
        diagnostics,
    }
}

fn intelligence_response(
    documents: &HashMap<Url, Document>,
    framework_config: &Option<FrameworkConfigLayer>,
    params: &serde_json::Value,
    method: &str,
) -> serde_json::Value {
    let Some(uri_text) = params
        .pointer("/textDocument/uri")
        .and_then(serde_json::Value::as_str)
    else {
        return serde_json::Value::Null;
    };
    let Ok(uri) = Url::parse(uri_text) else {
        return serde_json::Value::Null;
    };
    let Some(document) = documents.get(&uri) else {
        return serde_json::Value::Null;
    };
    let Some(position) = params
        .get("position")
        .and_then(|value| serde_json::from_value::<Position>(value.clone()).ok())
    else {
        return serde_json::Value::Null;
    };
    let ctx = resolve_document_context(&uri, &document.text, documents, framework_config);
    let index = intelligence::Index::with_context(
        &document.text,
        &ctx.imported,
        &ctx.sources,
        &ctx.native_libraries,
        ctx.allow_fragment,
        &ctx.active_natives,
    );
    match method {
        "completion" => index.completion(position),
        "hover" => index.hover(position).unwrap_or(serde_json::Value::Null),
        "definition" => index
            .definition(position, uri.as_str())
            .unwrap_or(serde_json::Value::Null),
        "references" => serde_json::to_value(
            index.references(
                position,
                uri.as_str(),
                params
                    .pointer("/context/includeDeclaration")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false),
            ),
        )
        .unwrap_or(serde_json::Value::Null),
        "signatureHelp" => index
            .signature_help(position)
            .unwrap_or(serde_json::Value::Null),
        _ => serde_json::Value::Null,
    }
}

#[cfg(test)]
fn analyze(text: &str) -> Vec<AlgoDiagnostic> {
    let uri = Url::parse("untitled:standalone.algo").expect("valid fallback URI");
    analyze_document(&uri, text, &HashMap::new())
}

#[cfg(test)]
fn analyze_document(
    uri: &Url,
    text: &str,
    documents: &HashMap<Url, Document>,
) -> Vec<AlgoDiagnostic> {
    resolve_document_context(uri, text, documents, &None).diagnostics
}

fn document_overrides(documents: &HashMap<Url, Document>) -> HashMap<PathBuf, String> {
    let mut overrides = HashMap::new();
    for (uri, document) in documents {
        if let Ok(path) = uri.to_file_path() {
            let canonical = fs::canonicalize(&path).unwrap_or(path);
            overrides.insert(canonical, document.text.clone());
        }
    }
    overrides
}

fn is_imported_module(
    uri: &Url,
    _tokens: &[crate::lexer::Token],
    documents: &HashMap<Url, Document>,
    overrides: &HashMap<PathBuf, String>,
    frameworks: &FrameworkEnvironment,
) -> bool {
    let Ok(path) = uri.to_file_path() else {
        return false;
    };
    if frameworks.is_framework_module_path(&path) {
        return true;
    }
    let target_canonical = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
    for (other_uri, other_doc) in documents {
        if other_uri == uri {
            continue;
        }
        if let Ok(other_path) = other_uri.to_file_path()
            && modules::file_imports_target(&other_path, &other_doc.text, &target_canonical)
        {
            return true;
        }
    }
    let mut search_dirs = Vec::new();
    if let Some(parent) = path.parent() {
        search_dirs.push(parent.to_path_buf());
        if let Some(grandparent) = parent.parent() {
            search_dirs.push(grandparent.to_path_buf());
        }
    }
    for dir in search_dirs {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let candidate = entry.path();
            if candidate == path
                || !candidate
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("algo"))
            {
                continue;
            }
            let canonical_candidate = fs::canonicalize(&candidate).unwrap_or(candidate.clone());
            if let Some(text) = overrides
                .get(&canonical_candidate)
                .cloned()
                .or_else(|| fs::read_to_string(&candidate).ok())
                && modules::file_imports_target(&candidate, &text, &target_canonical)
            {
                return true;
            }
        }
    }
    false
}

fn publish_affected(
    connection: &Connection,
    changed_uri: &Url,
    documents: &HashMap<Url, Document>,
    framework_config: &Option<FrameworkConfigLayer>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(document) = documents.get(changed_uri) {
        publish(
            connection,
            changed_uri,
            document,
            documents,
            framework_config,
        )?;
    }
    publish_dependents(connection, changed_uri, documents, framework_config)
}

fn publish_dependents(
    connection: &Connection,
    target_uri: &Url,
    documents: &HashMap<Url, Document>,
    framework_config: &Option<FrameworkConfigLayer>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let Ok(target_path) = target_uri.to_file_path() else {
        return Ok(());
    };
    let target_canonical = fs::canonicalize(&target_path).unwrap_or(target_path);
    for (other_uri, other_doc) in documents {
        if other_uri == target_uri {
            continue;
        }
        if let Ok(other_path) = other_uri.to_file_path()
            && modules::file_imports_target(&other_path, &other_doc.text, &target_canonical)
        {
            publish(
                connection,
                other_uri,
                other_doc,
                documents,
                framework_config,
            )?;
        }
    }
    Ok(())
}

fn publish(
    connection: &Connection,
    uri: &Url,
    document: &Document,
    documents: &HashMap<Url, Document>,
    framework_config: &Option<FrameworkConfigLayer>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let ctx = resolve_document_context(uri, &document.text, documents, framework_config);
    let diagnostics = convert_diagnostics(&document.text, uri, &ctx.sources, ctx.diagnostics);
    let params = PublishDiagnosticsParams::new(uri.clone(), diagnostics, Some(document.version));
    connection
        .sender
        .send(Notification::new("textDocument/publishDiagnostics".into(), params).into())?;
    Ok(())
}

fn publish_empty(
    connection: &Connection,
    uri: Url,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let params = PublishDiagnosticsParams::new(uri, Vec::new(), None);
    connection
        .sender
        .send(Notification::new("textDocument/publishDiagnostics".into(), params).into())?;
    Ok(())
}

fn convert_diagnostics(
    text: &str,
    uri: &Url,
    sources: &[SourceFile],
    diagnostics: Vec<AlgoDiagnostic>,
) -> Vec<Diagnostic> {
    let index = LineIndex::new(text);
    diagnostics
        .into_iter()
        .map(|diagnostic| {
            let source_range = index.span_to_range(diagnostic.span);
            let range = Range::new(
                position(source_range.start.line, source_range.start.character),
                position(source_range.end.line, source_range.end.character),
            );
            let severity = match diagnostic.severity {
                AlgoSeverity::Error => DiagnosticSeverity::ERROR,
                AlgoSeverity::Warning => DiagnosticSeverity::WARNING,
                AlgoSeverity::Information => DiagnosticSeverity::INFORMATION,
                AlgoSeverity::Hint => DiagnosticSeverity::HINT,
            };
            let related_information = diagnostic
                .related_information
                .into_iter()
                .filter_map(|related| {
                    let (related_uri, related_index) = match related.filename {
                        Some(ref filename) => {
                            let uri = Url::from_file_path(filename).ok()?;
                            let idx = sources
                                .iter()
                                .find(|s| s.path == PathBuf::from(filename))
                                .map(|s| LineIndex::new(&s.text))
                                .or_else(|| {
                                    fs::read_to_string(filename)
                                        .ok()
                                        .map(|text| LineIndex::new(&text))
                                })?;
                            (uri, idx)
                        }
                        None if related.span.source_id == diagnostic.span.source_id => {
                            (uri.clone(), LineIndex::new(text))
                        }
                        None => return None,
                    };
                    let related_range = related_index.span_to_range(related.span);
                    Some(DiagnosticRelatedInformation {
                        location: Location::new(
                            related_uri,
                            Range::new(
                                position(related_range.start.line, related_range.start.character),
                                position(related_range.end.line, related_range.end.character),
                            ),
                        ),
                        message: related.message,
                    })
                })
                .collect::<Vec<_>>();
            let code = diagnostic
                .code
                .map(|code| NumberOrString::String(code.to_owned()));
            Diagnostic::new(
                range,
                Some(severity),
                code,
                Some(format!("algo ({})", phase_name(diagnostic.phase))),
                diagnostic.message,
                (!related_information.is_empty()).then_some(related_information),
                None,
            )
        })
        .collect()
}

fn phase_name(phase: DiagnosticPhase) -> &'static str {
    match phase {
        DiagnosticPhase::Lexical => "lexical",
        DiagnosticPhase::Syntactic => "syntactic",
        DiagnosticPhase::Semantic => "semantic",
        DiagnosticPhase::Runtime => "runtime",
        DiagnosticPhase::Import => "import",
    }
}

fn position(line: usize, character: usize) -> Position {
    Position::new(
        line.min(u32::MAX as usize) as u32,
        character.min(u32::MAX as usize) as u32,
    )
}

/// Advertised synchronization mode, also used by capability tests.
pub fn text_sync_kind() -> TextDocumentSyncKind {
    TextDocumentSyncKind::FULL
}

#[cfg(test)]
mod tests {
    use super::*;
    use lsp_server::{Connection, Message, Notification, Request};
    use std::{thread, time::Duration};

    fn notification(method: &str, params: serde_json::Value) -> Message {
        Notification::new(method.into(), params).into()
    }

    #[test]
    fn diagnostics_use_utf16_positions_and_recovery_results() {
        let uri = Url::parse("file:///tmp/emoji.algo").unwrap();
        let diagnostics = convert_diagnostics("\"😀\"@", &uri, &[], analyze("\"😀\"@"));
        assert!(!diagnostics.is_empty());
        assert_eq!(diagnostics[0].range.start, Position::new(0, 4));
        assert_eq!(diagnostics[0].range.end, Position::new(0, 5));
    }

    #[test]
    fn memory_transport_handles_semantic_syntax_and_document_lifecycle() {
        let (server, client) = Connection::memory();
        let worker = thread::spawn(move || run(server).unwrap());
        client
            .sender
            .send(
                Request::new(
                    1.into(),
                    "initialize".into(),
                    serde_json::json!({"capabilities": {}}),
                )
                .into(),
            )
            .unwrap();
        let mut initialized = false;
        for _ in 0..10 {
            if matches!(
                client
                    .receiver
                    .recv_timeout(Duration::from_secs(1))
                    .unwrap(),
                Message::Response(_)
            ) {
                initialized = true;
                break;
            }
        }
        assert!(initialized);
        client
            .sender
            .send(notification("initialized", serde_json::json!({})))
            .unwrap();
        let uri = Url::parse("file:///tmp/test.algo").unwrap();
        let second_uri = Url::parse("file:///tmp/second.algo").unwrap();
        let semantic_error = "Algorithme Test\nDebut\nmissing = 1\nFin";
        client.sender.send(notification("textDocument/didOpen", serde_json::json!({"textDocument": {"uri": uri, "languageId": "algo", "version": 1, "text": semantic_error}}))).unwrap();
        let opened: Message = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        let Message::Notification(opened) = opened else {
            panic!("expected publish diagnostics");
        };
        assert_eq!(opened.method, "textDocument/publishDiagnostics");
        let open_params: PublishDiagnosticsParams = serde_json::from_value(opened.params).unwrap();
        assert_eq!(open_params.diagnostics.len(), 1);
        assert!(
            open_params.diagnostics[0]
                .message
                .contains("Undefined variable 'missing'")
        );
        assert_eq!(open_params.diagnostics[0].range.start, Position::new(2, 0));
        assert_eq!(open_params.diagnostics[0].range.end, Position::new(2, 7));
        assert_eq!(open_params.version, Some(1));

        client.sender.send(notification("textDocument/didOpen", serde_json::json!({"textDocument": {"uri": second_uri, "languageId": "algo", "version": 8, "text": "Algorithme Other\nDebut\nFin"}}))).unwrap();
        let second_open: Message = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        let Message::Notification(second_open) = second_open else {
            panic!("expected second document diagnostics");
        };
        let second_params: PublishDiagnosticsParams =
            serde_json::from_value(second_open.params).unwrap();
        assert_eq!(second_params.uri, second_uri);
        assert!(second_params.diagnostics.is_empty());
        assert_eq!(second_params.version, Some(8));

        client.sender.send(notification("textDocument/didChange", serde_json::json!({"textDocument": {"uri": uri, "version": 2}, "contentChanges": [{"text": "Algorithme Test\nDebut\nmissing =\nFin"}]}))).unwrap();
        let changed: Message = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        let Message::Notification(changed) = changed else {
            panic!("expected changed diagnostics");
        };
        let changed_params: PublishDiagnosticsParams =
            serde_json::from_value(changed.params).unwrap();
        assert_eq!(changed_params.version, Some(2));
        assert_eq!(changed_params.diagnostics.len(), 1);
        assert!(
            changed_params.diagnostics[0]
                .source
                .as_deref()
                .unwrap()
                .contains("syntactic")
        );
        assert!(
            !changed_params
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("Undefined variable"))
        );

        client.sender.send(notification("textDocument/didChange", serde_json::json!({"textDocument": {"uri": uri, "version": 3}, "contentChanges": [{"text": semantic_error}]}))).unwrap();
        let repaired_syntax: Message = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        let Message::Notification(repaired_syntax) = repaired_syntax else {
            panic!("expected semantic diagnostics after syntax repair");
        };
        let repaired_params: PublishDiagnosticsParams =
            serde_json::from_value(repaired_syntax.params).unwrap();
        assert_eq!(repaired_params.version, Some(3));
        assert_eq!(repaired_params.diagnostics.len(), 1);
        assert!(
            repaired_params.diagnostics[0]
                .message
                .contains("Undefined variable")
        );

        client.sender.send(notification("textDocument/didChange", serde_json::json!({"textDocument": {"uri": uri, "version": 4}, "contentChanges": [{"text": "Algorithme Test\nDebut\nEcrire(1)\nFin"}]}))).unwrap();
        let fixed: Message = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        let Message::Notification(fixed) = fixed else {
            panic!("expected cleared semantic diagnostics");
        };
        let fixed_params: PublishDiagnosticsParams = serde_json::from_value(fixed.params).unwrap();
        assert_eq!(fixed_params.version, Some(4));
        assert!(fixed_params.diagnostics.is_empty());

        let other_semantic_errors = "Algorithme Test\nVariables\nx: entier\nx: entier\nProcedure P(a: entier)\nDebut\nFin\nFonction F(a: entier): entier\nDebut\nF = a\nFin\nDebut\nx = \"bad\"\nP()\nEcrire(F(\"bad\"))\nFin";
        client.sender.send(notification("textDocument/didChange", serde_json::json!({"textDocument": {"uri": uri, "version": 5}, "contentChanges": [{"text": other_semantic_errors}]}))).unwrap();
        let reintroduced: Message = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        let Message::Notification(reintroduced) = reintroduced else {
            panic!("expected semantic diagnostic to return");
        };
        let reintroduced_params: PublishDiagnosticsParams =
            serde_json::from_value(reintroduced.params).unwrap();
        assert_eq!(reintroduced_params.version, Some(5));
        assert!(reintroduced_params.diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("Duplicate variable declaration 'x'")
        }));
        assert!(reintroduced_params.diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("Cannot assign chaine to variable 'x'")
        }));
        assert!(reintroduced_params.diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("Procedure 'P' expects 1 arguments, but 0 were provided")
        }));
        assert!(reintroduced_params.diagnostics.iter().any(|diagnostic| {
            diagnostic
                .message
                .contains("Argument 1 for 'F' expects entier, found chaine")
        }));
        client
            .sender
            .send(notification(
                "textDocument/didClose",
                serde_json::json!({"textDocument": {"uri": uri}}),
            ))
            .unwrap();
        let closed: Message = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        let Message::Notification(closed) = closed else {
            panic!("expected clearing diagnostics");
        };
        let closed_params: PublishDiagnosticsParams =
            serde_json::from_value(closed.params).unwrap();
        assert!(closed_params.diagnostics.is_empty());
        assert_eq!(closed_params.uri, uri);
        client
            .sender
            .send(Request::new(2.into(), "shutdown".into(), serde_json::Value::Null).into())
            .unwrap();
        assert!(matches!(
            client
                .receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap(),
            Message::Response(_)
        ));
        client
            .sender
            .send(notification("exit", serde_json::Value::Null))
            .unwrap();
        assert_eq!(worker.join().unwrap(), ExitStatus::Clean);
    }

    #[test]
    fn language_intelligence_is_available_over_json_rpc() {
        let (server, client) = Connection::memory();
        let worker = thread::spawn(move || run(server).unwrap());
        client
            .sender
            .send(
                Request::new(
                    1.into(),
                    "initialize".into(),
                    serde_json::json!({"capabilities": {}}),
                )
                .into(),
            )
            .unwrap();
        let Message::Response(initialized) = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
        else {
            panic!("expected initialize response");
        };
        let capabilities = initialized.result.unwrap()["capabilities"].clone();
        for capability in [
            "completionProvider",
            "hoverProvider",
            "definitionProvider",
            "referencesProvider",
            "signatureHelpProvider",
        ] {
            assert!(
                capabilities.get(capability).is_some(),
                "missing capability {capability}"
            );
        }
        client
            .sender
            .send(notification("initialized", serde_json::json!({})))
            .unwrap();
        let uri = Url::parse("file:///tmp/intelligence.algo").unwrap();
        let source = "Algorithme Demo\nConstantes\nLimite = 10\nVariables\nAge, age: entier\nProcedure Affiche(item: chaine, n: entier)\nVariables\nlocal: reel\nAge: reel\nDebut\nEcrire(item); Ecrire(Age)\nFin\nFonction Calculer(a: entier, b: reel): reel\nDebut\nCalculer = b\nFin\nDebut\nEcrire(\"😀\"); Age = 1\nEcrire(Calculer(Age, 2.0))\nAffiche(\"x\", 1)\nEcrire(long(\"x\"))\nFin";
        client.sender.send(notification("textDocument/didOpen", serde_json::json!({"textDocument":{"uri":uri,"languageId":"algo","version":1,"text":source}}))).unwrap();
        assert!(matches!(
            client
                .receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap(),
            Message::Notification(_)
        ));

        let query = |id: i32, method: &str, line: u32, character: u32, extra: serde_json::Value| {
            let mut params = serde_json::json!({"textDocument":{"uri":uri},"position":{"line":line,"character":character}});
            if let (Some(target), Some(values)) = (params.as_object_mut(), extra.as_object()) {
                target.extend(values.clone());
            }
            client
                .sender
                .send(Request::new(id.into(), method.into(), params).into())
                .unwrap();
            let Message::Response(response) = client
                .receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
            else {
                panic!("expected {method} response");
            };
            response.result.unwrap()
        };

        let completion = query(2, "textDocument/completion", 17, 0, serde_json::json!({}));
        let labels = completion["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|item| item["label"].as_str())
            .collect::<Vec<_>>();
        for label in [
            "Si", "entier", "long", "Age", "age", "Limite", "Affiche", "Calculer",
        ] {
            assert!(
                labels.contains(&label),
                "completion missing {label}: {labels:?}"
            );
        }
        assert!(
            !labels.contains(&"item"),
            "procedure parameter leaked into main scope"
        );
        let type_completion = query(16, "textDocument/completion", 4, 12, serde_json::json!({}));
        let type_labels = type_completion["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|item| item["label"].as_str())
            .collect::<Vec<_>>();
        assert!(type_labels.contains(&"reel"));
        assert!(!type_labels.contains(&"Calculer"));
        let local_completion = query(10, "textDocument/completion", 10, 0, serde_json::json!({}));
        let local_labels = local_completion["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|item| item["label"].as_str())
            .collect::<Vec<_>>();
        for label in ["item", "n", "local", "Age"] {
            assert!(
                local_labels.contains(&label),
                "local completion missing {label}: {local_labels:?}"
            );
        }
        let local_age_hover = query(18, "textDocument/hover", 10, 23, serde_json::json!({}));
        assert!(
            local_age_hover["contents"]["value"]
                .as_str()
                .unwrap()
                .contains("Age: reel")
        );

        let constant_hover = query(11, "textDocument/hover", 2, 1, serde_json::json!({}));
        assert!(
            constant_hover["contents"]["value"]
                .as_str()
                .unwrap()
                .contains("Limite: constant")
        );
        let parameter_definition =
            query(12, "textDocument/definition", 10, 8, serde_json::json!({}));
        assert_eq!(parameter_definition["range"]["start"]["line"], 5);
        let parameter_refs = query(
            13,
            "textDocument/references",
            5,
            18,
            serde_json::json!({"context":{"includeDeclaration":true}}),
        );
        assert_eq!(parameter_refs.as_array().unwrap().len(), 2);

        let age_byte = source.find("Age = 1").unwrap();
        let age_position = LineIndex::new(source).byte_to_position(age_byte);
        let hover = query(
            3,
            "textDocument/hover",
            age_position.line as u32,
            age_position.character as u32,
            serde_json::json!({}),
        );
        assert!(
            hover["contents"]["value"]
                .as_str()
                .unwrap_or_else(|| panic!("invalid hover: {hover}"))
                .contains("Age: entier")
        );
        assert_eq!(hover["range"]["start"]["character"], age_position.character);
        let unknown_hover = query(4, "textDocument/hover", 17, 99, serde_json::json!({}));
        assert!(unknown_hover.is_null());

        let definition = query(5, "textDocument/definition", 18, 17, serde_json::json!({}));
        assert_eq!(definition["uri"], uri.as_str());
        assert_eq!(definition["range"]["start"]["line"], 4);
        let function_definition =
            query(19, "textDocument/definition", 18, 8, serde_json::json!({}));
        assert_eq!(function_definition["range"]["start"]["line"], 12);
        let procedure_definition =
            query(20, "textDocument/definition", 19, 1, serde_json::json!({}));
        assert_eq!(procedure_definition["range"]["start"]["line"], 5);
        let references = query(
            6,
            "textDocument/references",
            4,
            1,
            serde_json::json!({"context":{"includeDeclaration":true}}),
        );
        assert_eq!(references.as_array().unwrap().len(), 3);

        let signature = query(
            7,
            "textDocument/signatureHelp",
            18,
            21,
            serde_json::json!({}),
        );
        assert!(
            signature["signatures"][0]["label"]
                .as_str()
                .unwrap()
                .starts_with("Fonction Calculer(a: entier, b: reel): reel")
        );
        assert_eq!(signature["activeParameter"], 1);
        let builtin_signature = query(
            8,
            "textDocument/signatureHelp",
            20,
            12,
            serde_json::json!({}),
        );
        assert!(
            builtin_signature["signatures"][0]["label"]
                .as_str()
                .unwrap()
                .starts_with("long(s: chaine)")
        );
        let procedure_signature = query(
            14,
            "textDocument/signatureHelp",
            19,
            13,
            serde_json::json!({}),
        );
        assert!(
            procedure_signature["signatures"][0]["label"]
                .as_str()
                .unwrap()
                .starts_with("Procedure Affiche(item: chaine, n: entier)")
        );
        assert_eq!(procedure_signature["activeParameter"], 1);

        let incomplete_uri = Url::parse("file:///tmp/incomplete.algo").unwrap();
        let incomplete_source = "Algorithme Incomplete\nFonction Calc(a: entier, b: entier): entier\nDebut\nCalc = a + b\nFin\nDebut\nEcrire(Calc(";
        client.sender.send(notification("textDocument/didOpen", serde_json::json!({"textDocument":{"uri":incomplete_uri,"languageId":"algo","version":1,"text":incomplete_source}}))).unwrap();
        assert!(matches!(
            client
                .receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap(),
            Message::Notification(_)
        ));
        let incomplete_params = serde_json::json!({"textDocument":{"uri":incomplete_uri},"position":{"line":6,"character":12}});
        client
            .sender
            .send(
                Request::new(
                    15.into(),
                    "textDocument/signatureHelp".into(),
                    incomplete_params,
                )
                .into(),
            )
            .unwrap();
        let Message::Response(incomplete_response) = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
        else {
            panic!("expected incomplete signature help");
        };
        assert!(
            incomplete_response.result.unwrap()["signatures"][0]["label"]
                .as_str()
                .unwrap()
                .starts_with("Fonction Calc(a: entier, b: entier): entier")
        );
        client.sender.send(Request::new(17.into(), "textDocument/completion".into(), serde_json::json!({"textDocument":{"uri":incomplete_uri},"position":{"line":6,"character":12}})).into()).unwrap();
        let Message::Response(incomplete_completion) = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
        else {
            panic!("expected completion in incomplete source");
        };
        assert!(
            incomplete_completion.result.unwrap()["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item["label"] == "Calc")
        );

        let type_uri = Url::parse("file:///tmp/type-reference.algo").unwrap();
        let type_source = "Algorithme TypeDemo\nTypes\nPersonne = Struct\nnom: chaine\nFinStruct\nVariables\np: Personne\nDebut\nEcrire(p.nom)\nFin";
        client.sender.send(notification("textDocument/didOpen", serde_json::json!({"textDocument":{"uri":type_uri,"languageId":"algo","version":1,"text":type_source}}))).unwrap();
        assert!(matches!(
            client
                .receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap(),
            Message::Notification(_)
        ));
        let type_position = LineIndex::new(type_source)
            .byte_to_position(type_source.find("Personne\nDebut").unwrap());
        client.sender.send(Request::new(21.into(), "textDocument/definition".into(), serde_json::json!({"textDocument":{"uri":type_uri},"position":{"line":type_position.line,"character":type_position.character}})).into()).unwrap();
        let Message::Response(type_definition) = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
        else {
            panic!("expected type definition");
        };
        assert_eq!(type_definition.result.unwrap()["range"]["start"]["line"], 2);
        client.sender.send(Request::new(22.into(), "textDocument/references".into(), serde_json::json!({"textDocument":{"uri":type_uri},"position":{"line":2,"character":1},"context":{"includeDeclaration":true}})).into()).unwrap();
        let Message::Response(type_references) = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
        else {
            panic!("expected type references");
        };
        assert_eq!(type_references.result.unwrap().as_array().unwrap().len(), 2);

        client
            .sender
            .send(Request::new(9.into(), "shutdown".into(), serde_json::Value::Null).into())
            .unwrap();
        let _ = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        client
            .sender
            .send(notification("exit", serde_json::Value::Null))
            .unwrap();
        assert_eq!(worker.join().unwrap(), ExitStatus::Clean);
    }

    #[test]
    fn lsp_resolves_imports_transitive_dependencies_cycles_and_live_changes() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("algo_lsp_imports_{}_{}", std::process::id(), nonce));
        fs::create_dir_all(&root).unwrap();

        let base_path = root.join("Base.algo");
        let math_path = root.join("Math.algo");
        let main_path = root.join("Main.algo");
        let cycle_a = root.join("CycleA.algo");
        let cycle_b = root.join("CycleB.algo");

        fs::write(
            &base_path,
            "Fonction Double(x: entier): entier\nDebut\nDouble = x * 2\nFinFonction",
        )
        .unwrap();
        fs::write(
            &math_path,
            "Importer \"Base.algo\"\nProcedure LogVal(v: entier)\nDebut\nEcrire(v)\nFinProcedure\nFonction AddDouble(a: entier, b: entier): entier\nDebut\nAddDouble = a + Double(b)\nFinFonction",
        ).unwrap();
        let main_source =
            "Algorithme Main\nImporter \"Math.algo\"\nDebut\nLogVal(AddDouble(1, 2))\nFin";
        fs::write(&main_path, main_source).unwrap();

        let main_uri = Url::from_file_path(&main_path).unwrap();
        let math_uri = Url::from_file_path(&math_path).unwrap();

        let (server, client) = Connection::memory();
        let worker = thread::spawn(move || run(server).unwrap());
        client
            .sender
            .send(
                Request::new(
                    1.into(),
                    "initialize".into(),
                    serde_json::json!({"capabilities": {}}),
                )
                .into(),
            )
            .unwrap();
        let _ = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        client
            .sender
            .send(notification("initialized", serde_json::json!({})))
            .unwrap();

        client.sender.send(notification("textDocument/didOpen", serde_json::json!({
            "textDocument": {"uri": main_uri, "languageId": "algo", "version": 1, "text": main_source}
        }))).unwrap();
        let Message::Notification(diag_main) = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
        else {
            panic!("expected publishDiagnostics");
        };
        assert_eq!(diag_main.params["diagnostics"].as_array().unwrap().len(), 0);

        // Open Math.algo (declaration-only module without Algorithme) -> 0 errors
        let math_text = fs::read_to_string(&math_path).unwrap();
        client.sender.send(notification("textDocument/didOpen", serde_json::json!({
            "textDocument": {"uri": math_uri, "languageId": "algo", "version": 1, "text": math_text}
        }))).unwrap();
        for _ in 0..2 {
            let Message::Notification(n) = client
                .receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
            else {
                panic!("expected notification");
            };
            assert_eq!(n.params["diagnostics"].as_array().unwrap().len(), 0);
        }

        // Edit Math.algo in memory to remove AddDouble -> Main.algo should report Undefined function
        client.sender.send(notification("textDocument/didChange", serde_json::json!({
            "textDocument": {"uri": math_uri, "version": 2},
            "contentChanges": [{"text": "Procedure LogVal(v: entier)\nDebut\nEcrire(v)\nFinProcedure"}]
        }))).unwrap();
        let mut main_has_undefined = false;
        for _ in 0..2 {
            let Message::Notification(n) = client
                .receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
            else {
                panic!("expected notification");
            };
            if n.params["uri"] == main_uri.as_str() {
                main_has_undefined = n.params["diagnostics"].as_array().unwrap().iter().any(|d| {
                    d["message"]
                        .as_str()
                        .unwrap()
                        .contains("Undefined function 'AddDouble'")
                });
            }
        }
        assert!(main_has_undefined);

        // Edit Main.algo to reference a missing import
        client.sender.send(notification("textDocument/didChange", serde_json::json!({
            "textDocument": {"uri": main_uri, "version": 2},
            "contentChanges": [{"text": "Algorithme Main\nImporter \"Missing.algo\"\nDebut\nEcrire(1)\nFin"}]
        }))).unwrap();
        let Message::Notification(n) = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
        else {
            panic!("expected notification");
        };
        assert_eq!(n.params["uri"], main_uri.as_str());
        let saw_missing_import = n.params["diagnostics"].as_array().unwrap().iter().any(|d| {
            d["message"]
                .as_str()
                .unwrap()
                .contains("Could not resolve imported file")
        });
        assert!(saw_missing_import);

        // Circular import check
        fs::write(
            &cycle_a,
            "Algorithme CycleA\nImporter \"CycleB.algo\"\nDebut\nEcrire(1)\nFin",
        )
        .unwrap();
        fs::write(
            &cycle_b,
            "Importer \"CycleA.algo\"\nFonction F(): entier\nDebut\nF = 1\nFinFonction",
        )
        .unwrap();
        let cycle_uri = Url::from_file_path(&cycle_a).unwrap();
        let cycle_diags = analyze_document(
            &cycle_uri,
            &fs::read_to_string(&cycle_a).unwrap(),
            &HashMap::new(),
        );
        assert!(
            cycle_diags
                .iter()
                .any(|d| d.message.contains("Circular import detected"))
        );

        client
            .sender
            .send(Request::new(9.into(), "shutdown".into(), serde_json::Value::Null).into())
            .unwrap();
        let _ = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        client
            .sender
            .send(notification("exit", serde_json::Value::Null))
            .unwrap();
        assert_eq!(worker.join().unwrap(), ExitStatus::Clean);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn memory_transport_exposes_imported_algoxh_semantics_and_completion() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("algo_lsp_native_{}_{}", std::process::id(), nonce));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("A2D.algoxh"), include_str!("../A2D/A2D.algoxh")).unwrap();
        let source = "Importer \"A2D.algoxh\"\nAlgorithme Demo\nVariables\nink: Color\nlight: PointLight\nDebut\nSetLightingEnabled(VRAI)\nDrawRectangle(0, 0, 10, 10, ink)\nDrawText(\"demo\", CreateVector(0, 0), 12, ink)\nEcrire(KeyA + FilterNearest + BlendAdditive)\nFin";
        let uri = Url::from_file_path(root.join("Demo.algo")).unwrap();
        let (server, client) = Connection::memory();
        let worker = thread::spawn(move || run(server).unwrap());
        client.sender.send(Request::new(1.into(), "initialize".into(), serde_json::json!({
            "capabilities": {}, "initializationOptions": {"frameworks": {"importRoots": [root.to_string_lossy()]}}
        })).into()).unwrap();
        let _ = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        client
            .sender
            .send(notification("initialized", serde_json::json!({})))
            .unwrap();
        client
            .sender
            .send(notification(
                "textDocument/didOpen",
                serde_json::json!({
                    "textDocument": {"uri": uri, "languageId": "algo", "version": 1, "text": source}
                }),
            ))
            .unwrap();
        let Message::Notification(diagnostics) = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
        else {
            panic!("expected diagnostics")
        };
        assert!(
            diagnostics.params["diagnostics"]
                .as_array()
                .unwrap()
                .is_empty(),
            "{:?}",
            diagnostics.params["diagnostics"]
        );
        let key_position = source.lines().nth(9).unwrap().find("KeyA").unwrap();
        client.sender.send(Request::new(2.into(), "textDocument/completion".into(), serde_json::json!({
                    "textDocument": {"uri": uri}, "position": {"line": 9, "character": key_position + 3}
        })).into()).unwrap();
        let Message::Response(completion) = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
        else {
            panic!("expected completion response")
        };
        let items = completion.result.unwrap()["items"]
            .as_array()
            .unwrap()
            .clone();
        assert!(
            items
                .iter()
                .any(|item| item["label"] == "KeyA" && item["kind"] == 21)
        );
        for (id, prefix, expected) in [
            (5, "Filter", "FilterNearest"),
            (6, "SetLight", "SetLightingEnabled"),
            (7, "CreatePoint", "CreatePointLight"),
        ] {
            let (line_number, column) = if prefix == "CreatePoint" {
                (9, source.lines().nth(9).unwrap().len())
            } else {
                let line_number = if prefix == "Filter" { 9 } else { 6 };
                let line = source.lines().nth(line_number).unwrap();
                (line_number, line.find(prefix).unwrap() + prefix.len())
            };
            client.sender.send(Request::new(id.into(), "textDocument/completion".into(), serde_json::json!({
                "textDocument": {"uri": uri}, "position": {"line": line_number, "character": column}
            })).into()).unwrap();
            let Message::Response(response) = client
                .receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
            else {
                panic!("expected prefix completion")
            };
            let prefix_items = response.result.unwrap()["items"]
                .as_array()
                .unwrap()
                .clone();
            let item = prefix_items
                .iter()
                .find(|item| item["label"] == expected)
                .expect("expected imported declaration");
            if expected == "CreatePointLight" {
                assert!(item["documentation"].is_string());
            }
        }
        client
            .sender
            .send(Request::new(9.into(), "textDocument/hover".into(), serde_json::json!({
                "textDocument": {"uri": uri}, "position": {"line": 9, "character": key_position + 1}
            })).into()).unwrap();
        let Message::Response(hover) = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
        else {
            panic!("expected imported symbol hover")
        };
        assert!(
            hover.result.unwrap()["contents"]["value"]
                .as_str()
                .unwrap()
                .contains("KeyA")
        );
        client
            .sender
            .send(Request::new(10.into(), "textDocument/definition".into(), serde_json::json!({
                "textDocument": {"uri": uri}, "position": {"line": 9, "character": key_position + 1}
            })).into()).unwrap();
        let Message::Response(definition) = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
        else {
            panic!("expected imported symbol definition")
        };
        assert!(
            definition.result.unwrap()["uri"]
                .as_str()
                .unwrap()
                .ends_with("A2D.algoxh")
        );
        client
            .sender
            .send(
                Request::new(
                    3.into(),
                    "textDocument/signatureHelp".into(),
                    serde_json::json!({
                    "textDocument": {"uri": uri}, "position": {"line": 6, "character": 20}
                    }),
                )
                .into(),
            )
            .unwrap();
        let Message::Response(signature) = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
        else {
            panic!("expected signature response")
        };
        assert!(
            signature.result.unwrap()["signatures"][0]["label"]
                .as_str()
                .unwrap()
                .contains("SetLightingEnabled")
        );
        let ordinary_uri = Url::from_file_path(root.join("Ordinary.algo")).unwrap();
        let ordinary_source = "Algorithme Ordinary\nDebut\nEcrire(1)\nFin";
        client.sender.send(notification("textDocument/didOpen", serde_json::json!({
            "textDocument": {"uri": ordinary_uri, "languageId": "algo", "version": 1, "text": ordinary_source}
        }))).unwrap();
        let _ = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        client.sender.send(Request::new(8.into(), "textDocument/completion".into(), serde_json::json!({
            "textDocument": {"uri": ordinary_uri}, "position": {"line": 2, "character": 9}
        })).into()).unwrap();
        let Message::Response(ordinary_completion) = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
        else {
            panic!("expected ordinary completion")
        };
        assert!(
            !ordinary_completion.result.unwrap()["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item["label"] == "KeyA")
        );
        client
            .sender
            .send(Request::new(4.into(), "shutdown".into(), serde_json::Value::Null).into())
            .unwrap();
        let _ = client
            .receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap();
        client
            .sender
            .send(notification("exit", serde_json::Value::Null))
            .unwrap();
        assert_eq!(worker.join().unwrap(), ExitStatus::Clean);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn lsp_validates_modules_vs_standalone_programs_and_expression_types() {
        // Standalone program without Algorithme is valid
        assert!(analyze("Debut\nEcrire(1)\nFin").is_empty());

        // Valid standalone program with Algorithme
        assert!(analyze("Algorithme Ok\nDebut\nEcrire(1)\nFin").is_empty());

        // Headerless declaration-only file (e.g. unimported module) is valid without Debut
        assert!(analyze("Procedure Hello()\ndebut\nEcrire(\"Hello World\")\nfin").is_empty());

        // Headered standalone program still requires Debut and a name when Algorithme is present
        let missing_debut = analyze("Algorithme Incomplete\nVariables\nx: entier");
        assert!(
            missing_debut
                .iter()
                .any(|d| d.message.contains("Expected 'Debut'"))
        );
        let missing_name = analyze("Algorithme\nDebut\nEcrire(1)\nFin");
        assert!(missing_name.iter().any(|d| {
            d.message
                .contains("Expected a program name after 'Algorithme'")
        }));

        // Malformed imported module reports its syntax error without requiring Algorithme
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("algo_lsp_mod_{}_{}", std::process::id(), nonce));
        fs::create_dir_all(&root).unwrap();
        let app_path = root.join("App.algo");
        let mod_path = root.join("BadMod.algo");
        fs::write(
            &app_path,
            "Algorithme App\nImporter \"BadMod.algo\"\nDebut\nEcrire(1)\nFin",
        )
        .unwrap();
        fs::write(&mod_path, "Fonction Broken(: entier\nDebut\nFinFonction").unwrap();
        let mod_uri = Url::from_file_path(&mod_path).unwrap();
        let mod_diags = analyze_document(
            &mod_uri,
            &fs::read_to_string(&mod_path).unwrap(),
            &HashMap::new(),
        );
        assert!(!mod_diags.is_empty());
        assert!(!mod_diags.iter().any(|d| {
            d.message
                .contains("Every program must start with 'Algorithme'")
        }));
        fs::remove_dir_all(&root).unwrap();

        // Expression type inference matching interpreter semantics
        assert!(
            analyze(
                "Algorithme RealDiv\nVariables\n  somme: reel\nDebut\n  Ecrire(somme / 5)\nFin",
            )
            .is_empty()
        );
        let int_div_only = analyze(
            "Algorithme IntDivOnly\nVariables\n  somme: reel\nDebut\n  Ecrire(somme div 5)\nFin",
        );
        assert!(int_div_only.iter().any(|d| {
            d.message
                .contains("Operator 'div' requires two entier operands, found reel and entier")
        }));

        assert!(analyze("Algorithme IntDiv\nVariables\n  total: entier\nDebut\n  Ecrire(total / 5, 10 / 2)\nFin").is_empty());
        assert!(analyze("Algorithme MixedArith\nVariables\n  n: entier\n  r: reel\nDebut\n  r = 2.5 * (n + 1) - 0.5\nFin").is_empty());

        let local_scope = analyze(
            "Algorithme LocalScope\nFonction Calc(a: entier): reel\nVariables\n  b: reel\nDebut\n  b = a * 1.5\n  Calc = b\nFinFonction\nDebut\n  Ecrire(Calc(2))\nFin",
        );
        assert!(local_scope.is_empty());

        let undef = analyze("Algorithme Undef\nDebut\n  Ecrire(unknownVar + 1)\nFin");
        assert!(
            undef
                .iter()
                .any(|d| d.message.contains("Undefined variable 'unknownVar'"))
        );

        let incompat =
            analyze("Algorithme Incompat\nVariables\n  s: chaine\nDebut\n  Ecrire(s * 2)\nFin");
        assert!(incompat.iter().any(|d| d.category == "Type error"));
    }
}
