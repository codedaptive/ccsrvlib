use super::SERVER_STOP_METHOD;
use serde_json::Value;

pub fn stop_request_id(line: &str) -> Option<Value> {
    let request: Value = serde_json::from_str(line.trim()).ok()?;
    (request.get("method")?.as_str()? == SERVER_STOP_METHOD).then(|| request["id"].clone())
}
