use super::Session;
use ccsrv_daemon::{Drain, ToolId};
use ccsrv_mcp::LineHandler;
use serde_json::{json, Value};
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

fn session() -> Session {
    Session {
        tool: ToolId { name: "refalpha", label: "refalpha", env_prefix: "REFALPHA" },
        pid: 41,
        version: "9.8.7",
        state_dir: "/state/refalpha".into(),
        database: "/state/refalpha/state.db".into(),
        starts: 3,
        drain: Drain::new(),
        waiting: Arc::new(AtomicUsize::new(2)),
    }
}

#[test]
fn handle_line_answers_each_message() {
    let cases = [
        (
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
            Some(json!({"jsonrpc": "2.0", "id": 1, "result": {
                "protocolVersion": "2025-06-18",
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "refalpha", "version": "9.8.7"},
            }})),
        ),
        (r#"{"jsonrpc":"2.0","id":"a","method":"ping"}"#, Some(json!({"jsonrpc": "2.0", "id": "a", "result": {}}))),
        (
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"nope"}}"#,
            Some(json!({"jsonrpc": "2.0", "id": 2, "error": {"code": -32602, "message": "Unknown tool: nope"}})),
        ),
        (
            r#"{"jsonrpc":"2.0","id":3,"method":"nope/nope"}"#,
            Some(json!({"jsonrpc": "2.0", "id": 3, "error": {"code": -32601, "message": "Method not found: nope/nope"}})),
        ),
        (r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, None),
        (r#"{"jsonrpc":"2.0","id":4,"result":{}}"#, None),
    ];
    for (line, expected) in cases {
        let reply = session().handle_line(line).map(|reply| serde_json::from_str::<Value>(&reply).unwrap());
        assert_eq!(reply, expected, "{line}");
    }
}

#[test]
fn handle_line_answers_a_line_that_is_not_json_with_a_parse_error() {
    let reply: Value = serde_json::from_str(&session().handle_line("{not json").unwrap()).unwrap();
    assert_eq!(reply["error"]["code"], -32700);
    assert_eq!(reply.get("id"), Some(&Value::Null));
}

#[test]
fn handle_line_lists_hello_and_wait() {
    let line = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;
    let reply: Value = serde_json::from_str(&session().handle_line(line).unwrap()).unwrap();
    let tools = reply["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.iter().map(|tool| tool["name"].as_str().unwrap()).collect::<Vec<_>>(), ["hello", "wait"]);
    for tool in tools {
        assert!(tool["description"].is_string(), "{tool}");
        assert_eq!(tool["inputSchema"], json!({"type": "object"}), "{tool}");
    }
}

#[test]
fn handle_line_answers_hello_with_the_sessions_fields_as_text() {
    let line = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"hello"}}"#;
    let reply: Value = serde_json::from_str(&session().handle_line(line).unwrap()).unwrap();
    assert_eq!(reply["result"]["content"][0]["type"], "text");
    let text: Value = serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(
        text,
        json!({
            "tool": "refalpha",
            "pid": 41,
            "stateDir": "/state/refalpha",
            "database": "/state/refalpha/state.db",
            "starts": 3,
            "waiting": 2,
        })
    );
}
