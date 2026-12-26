use super::SERVER_STOP_METHOD;
use serde_json::json;

pub fn stop_request_line(id: u64) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": SERVER_STOP_METHOD}).to_string()
}
