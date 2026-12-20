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
                        "capabilities": {"textDocumentSync": {"openClose": true, "change": 1}},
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
}
