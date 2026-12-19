use std::{io::Write, process::Command};

use serde_json::{Value, json};

#[test]
fn exposes_parser_through_mcp_stdio() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_perven-mcp"))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("MCP server should start");

    {
        let input = child.stdin.as_mut().expect("stdin should be piped");
        let requests = [
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2025-11-25",
                    "capabilities": {},
                    "clientInfo": { "name": "perven-test", "version": "0.1.0" }
                }
            }),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} }),
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {
                    "name": "parse_java_stack_trace",
                    "arguments": {
                        "stack_trace": "java.lang.RuntimeException: failure\n\tat example.Main.run(Main.java:12)"
                    }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "tools/call",
                "params": {
                    "name": "parse_java_stack_trace",
                    "arguments": { "stack_trace": "not a stack trace" }
                }
            }),
        ];

        for request in requests {
            writeln!(input, "{request}").expect("request should be written");
        }
    }
    drop(child.stdin.take());

    let output = child
        .wait_with_output()
        .expect("MCP server should finish after stdin closes");
    assert!(
        output.status.success(),
        "server failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let responses: Vec<Value> = String::from_utf8(output.stdout)
        .expect("server output should be UTF-8")
        .lines()
        .map(|line| serde_json::from_str(line).expect("stdout should contain MCP JSON messages"))
        .collect();

    let tool_list = response_with_id(&responses, 2);
    assert_eq!(
        tool_list["result"]["tools"][0]["name"],
        "parse_java_stack_trace"
    );

    let parsed = response_with_id(&responses, 3);
    assert_eq!(
        parsed["result"]["structuredContent"]["exception"]["exception_type"],
        "java.lang.RuntimeException"
    );
    assert_eq!(
        parsed["result"]["structuredContent"]["exception"]["frames"][0]["source"]["File"]["line_number"],
        12
    );

    let malformed = response_with_id(&responses, 4);
    assert_eq!(malformed["result"]["isError"], true);
    assert_eq!(
        malformed["result"]["content"][0]["text"],
        "invalid exception header on line 1: not a stack trace"
    );
}

fn response_with_id(responses: &[Value], id: u64) -> &Value {
    responses
        .iter()
        .find(|response| response["id"] == id)
        .expect("response id should be present")
}
