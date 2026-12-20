//! Synchronous Language Server Protocol transport and document analysis.

use crate::{
    diagnostics::{
        Diagnostic as AlgoDiagnostic, DiagnosticPhase, DiagnosticSeverity as AlgoSeverity,
    },
    lexer::Lexer,
    parser::Parser,
    semantic,
    source_positions::LineIndex,
};
use lsp_server::{Connection, Message, Notification, Response};
use lsp_types::{
    Diagnostic, DiagnosticRelatedInformation, DiagnosticSeverity, Location, NumberOrString,
    Position, PublishDiagnosticsParams, Range, TextDocumentSyncKind, Url,
};
use std::collections::HashMap;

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
                let response = intelligence_response(&documents, &params, "completion");
                connection
                    .sender
                    .send(Response::new_ok(request.id, response).into())?;
            }
            Message::Request(request) if request.method == "textDocument/hover" => {
                let params = request.params;
                let response = intelligence_response(&documents, &params, "hover");
                connection
                    .sender
                    .send(Response::new_ok(request.id, response).into())?;
            }
            Message::Request(request) if request.method == "textDocument/definition" => {
                let params = request.params;
                let response = intelligence_response(&documents, &params, "definition");
                connection
                    .sender
                    .send(Response::new_ok(request.id, response).into())?;
            }
            Message::Request(request) if request.method == "textDocument/references" => {
                let params = request.params;
                let response = intelligence_response(&documents, &params, "references");
                connection
                    .sender
                    .send(Response::new_ok(request.id, response).into())?;
            }
            Message::Request(request) if request.method == "textDocument/signatureHelp" => {
                let params = request.params;
                let response = intelligence_response(&documents, &params, "signatureHelp");
                connection
                    .sender
                    .send(Response::new_ok(request.id, response).into())?;
            }
            Message::Request(request) => {
                connection.sender.send(
                    Response::new_err(request.id, -32601, "Method not found".into()).into(),
                )?;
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
                publish(&connection, &uri, &document)?;
                documents.insert(uri, document);
            }
            Message::Notification(notification)
                if notification.method == "textDocument/didChange" =>
            {
                let params: lsp_types::DidChangeTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                if let Some(document) = documents.get_mut(&params.text_document.uri) {
                    if params.text_document.version > document.version
                        && params
                            .content_changes
                            .iter()
                            .all(|change| change.range.is_none())
                    {
                        if let Some(change) = params.content_changes.last() {
                            document.text.clone_from(&change.text);
                            document.version = params.text_document.version;
                            publish(&connection, &params.text_document.uri, document)?;
                        }
                    }
                }
            }
            Message::Notification(notification)
                if notification.method == "textDocument/didClose" =>
            {
                let params: lsp_types::DidCloseTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                documents.remove(&params.text_document.uri);
                publish_empty(&connection, params.text_document.uri)?;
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

fn intelligence_response(
    documents: &HashMap<Url, Document>,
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
    let index = intelligence::Index::new(&document.text);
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

fn analyze(text: &str) -> Vec<AlgoDiagnostic> {
    let lexed = Lexer::new(text).tokenize_recovering();
    let parsed = Parser::parse_lexed_recovering(lexed, false);
    let program = match parsed.into_program() {
        Ok(program) => program,
        Err(diagnostics) => return diagnostics,
    };
    semantic::analyze(&program)
}

fn publish(
    connection: &Connection,
    uri: &Url,
    document: &Document,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let diagnostics = convert_diagnostics(&document.text, uri, analyze(&document.text));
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

fn convert_diagnostics(text: &str, uri: &Url, diagnostics: Vec<AlgoDiagnostic>) -> Vec<Diagnostic> {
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
                    let related_uri = match related.filename {
                        Some(filename) => Url::from_file_path(filename).ok()?,
                        None if related.span.source_id == diagnostic.span.source_id => uri.clone(),
                        None => return None,
                    };
                    let related_range = index.span_to_range(related.span);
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
        let diagnostics = convert_diagnostics("\"😀\"@", &uri, analyze("\"😀\"@"));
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
}
