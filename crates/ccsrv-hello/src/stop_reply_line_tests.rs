use super::stop_reply_line;
use serde_json::{json, Value};

#[test]
fn answers_with_an_empty_result_under_the_request_id() {
    let rows = [
        (json!(3), json!({"jsonrpc": "2.0", "id": 3, "result": {}})),
        (json!("a"), json!({"jsonrpc": "2.0", "id": "a", "result": {}})),
    ];
    for (id, expected) in rows {
        let line = stop_reply_line(&id);
        assert!(!line.contains('\n'), "id {id}");
        assert_eq!(serde_json::from_str::<Value>(&line).unwrap(), expected, "id {id}");
    }
}
