use std::io::Write;
use std::process::{Command, Stdio};

fn frame(value: serde_json::Value) -> Vec<u8> {
    let body = serde_json::to_vec(&value).unwrap();
    let mut bytes = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
    bytes.extend(body);
    bytes
}

#[test]
fn stdio_binary_emits_only_framed_json_rpc_and_exits_cleanly() {
    let mut input = Vec::new();
    input.extend(frame(serde_json::json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}})));
    input.extend(frame(
        serde_json::json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
    ));
    input.extend(frame(serde_json::json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///tmp/stdio.algo","languageId":"algo","version":1,"text":"@"}}})));
    input.extend(frame(
        serde_json::json!({"jsonrpc":"2.0","id":2,"method":"shutdown","params":null}),
    ));
    input.extend(frame(
        serde_json::json!({"jsonrpc":"2.0","method":"exit","params":null}),
    ));

    let mut child = Command::new(env!("CARGO_BIN_EXE_algo-lsp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(&input).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("algo-lsp:"));
    let mut rest = stdout.as_bytes();
    let mut messages = Vec::new();
    while !rest.is_empty() {
        let boundary = rest
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("LSP header terminator");
        let header = std::str::from_utf8(&rest[..boundary]).unwrap();
        let length: usize = header
            .strip_prefix("Content-Length: ")
            .unwrap()
            .parse()
            .unwrap();
        rest = &rest[boundary + 4..];
        assert!(rest.len() >= length, "truncated protocol body");
        messages.push(serde_json::from_slice::<serde_json::Value>(&rest[..length]).unwrap());
        rest = &rest[length..];
    }
    assert!(messages.iter().any(|message| message["id"] == 1
        && message["result"]["capabilities"]["textDocumentSync"]["change"] == 1));
    assert!(
        messages
            .iter()
            .any(|message| message["method"] == "textDocument/publishDiagnostics")
    );
    assert!(
        messages
            .iter()
            .any(|message| message["id"] == 2 && message["result"].is_null())
    );
}
