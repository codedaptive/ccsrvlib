use super::stop_request_id;
use serde_json::{json, Value};

#[test]
fn gives_the_id_of_a_stop_request_only() {
    let rows = [
        (r#"{"jsonrpc":"2.0","id":7,"method":"server/stop"}"#, Some(json!(7))),
        (r#"{"jsonrpc":"2.0","method":"server/stop"}"#, Some(Value::Null)),
        (r#"{"jsonrpc":"2.0","id":7,"method":"tools/call"}"#, None),
        ("not json", None),
        ("", None),
    ];
    for (line, expected) in rows {
        assert_eq!(stop_request_id(line), expected, "line {line:?}");
    }
}
