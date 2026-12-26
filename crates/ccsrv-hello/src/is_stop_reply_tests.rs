use super::is_stop_reply;

#[test]
fn accepts_only_a_result_under_the_request_id() {
    let rows = [
        (r#"{"jsonrpc":"2.0","id":1,"result":{}}"#, 1, true),
        (r#"{"jsonrpc":"2.0","id":1,"result":{}}"#, 2, false),
        (r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"Method not found"}}"#, 1, false),
        ("", 1, false),
        (r#"{"id":1,"result":{},"error":{}}"#, 1, false),
    ];
    for (line, id, expected) in rows {
        assert_eq!(is_stop_reply(line, id), expected, "line {line:?}, id {id}");
    }
}
