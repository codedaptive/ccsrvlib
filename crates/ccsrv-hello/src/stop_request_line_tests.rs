use super::stop_request_line;
use serde_json::{json, Value};

#[test]
fn asks_the_server_to_stop_under_the_given_id() {
    let rows = [
        (1, json!({"jsonrpc": "2.0", "id": 1, "method": "server/stop"})),
        (42, json!({"jsonrpc": "2.0", "id": 42, "method": "server/stop"})),
    ];
    for (id, expected) in rows {
        let line = stop_request_line(id);
        assert!(!line.contains('\n'), "id {id}");
        assert_eq!(serde_json::from_str::<Value>(&line).unwrap(), expected, "id {id}");
    }
}
