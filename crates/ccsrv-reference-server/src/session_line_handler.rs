use super::{Session, VERSION};
use ccsrv_mcp::LineHandler;
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::time::Duration;

const DRAIN_POLL: Duration = Duration::from_millis(10);

impl LineHandler for Session {
    fn handle_line(&self, line: &str) -> Option<String> {
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            let error = json!({"code": -32700, "message": "Parse error"});
            return Some(json!({"jsonrpc": "2.0", "id": null, "error": error}).to_string());
        };
        let id = message.get("id")?;
        let method = message.get("method")?.as_str()?;
        let reply = match answer(self, method, &message["params"]) {
            Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
            Err(error) => json!({"jsonrpc": "2.0", "id": id, "error": error}),
        };
        Some(reply.to_string())
    }
}

fn answer(session: &Session, method: &str, params: &Value) -> Result<Value, Value> {
    match method {
        "initialize" => Ok(json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {"tools": {}},
            "serverInfo": {"name": session.tool.name, "version": VERSION},
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": [
            {
                "name": "hello",
                "description": "Names the server process, its state directory and its database.",
                "inputSchema": {"type": "object"},
            },
            {
                "name": "wait",
                "description": "Answers once the server starts to drain.",
                "inputSchema": {"type": "object"},
            },
        ]})),
        "tools/call" => call_tool(session, params["name"].as_str().unwrap_or_default()),
        other => Err(json!({"code": -32601, "message": format!("Method not found: {other}")})),
    }
}

fn call_tool(session: &Session, name: &str) -> Result<Value, Value> {
    let answer = match name {
        "hello" => json!({
            "tool": session.tool.name,
            "pid": session.pid,
            "stateDir": session.state_dir.to_string_lossy(),
            "database": session.database.to_string_lossy(),
            "starts": session.starts,
            "waiting": session.waiting.load(Ordering::SeqCst),
        }),
        "wait" => {
            session.waiting.fetch_add(1, Ordering::SeqCst);
            while !session.drain.is_draining() {
                std::thread::sleep(DRAIN_POLL);
            }
            session.waiting.fetch_sub(1, Ordering::SeqCst);
            json!({"pid": session.pid, "draining": true})
        }
        other => return Err(json!({"code": -32602, "message": format!("Unknown tool: {other}")})),
    };
    Ok(json!({"content": [{"type": "text", "text": answer.to_string()}]}))
}
