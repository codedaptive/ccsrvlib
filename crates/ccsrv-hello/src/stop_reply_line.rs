use serde_json::{json, Value};

pub fn stop_reply_line(id: &Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "result": {}}).to_string()
}
