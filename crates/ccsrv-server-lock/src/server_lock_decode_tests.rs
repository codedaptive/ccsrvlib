use super::ServerLock;

fn expected() -> ServerLock {
    ServerLock {
        pid: 17,
        version: "1.2.3".to_string(),
        socket_path: "/tmp/ccting.sock".to_string(),
        started_at: 1700000000000,
        state_dir: "/state".to_string(),
        state_id: "abc".to_string(),
    }
}

#[test]
fn decode_returns_only_a_complete_record_with_a_state_id() {
    let rows: &[(&str, &str, Option<ServerLock>)] = &[
        ("empty", "", None),
        ("whitespace only", " \n\t ", None),
        ("not json", "not json", None),
        (
            "missing stateId",
            r#"{"pid":17,"version":"1.2.3","socketPath":"/tmp/ccting.sock","startedAt":1700000000000,"stateDir":"/state"}"#,
            None,
        ),
        (
            "pid of the wrong type",
            r#"{"pid":"17","version":"1.2.3","socketPath":"/tmp/ccting.sock","startedAt":1700000000000,"stateDir":"/state","stateId":"abc"}"#,
            None,
        ),
        (
            "empty stateId",
            r#"{"pid":17,"version":"1.2.3","socketPath":"/tmp/ccting.sock","startedAt":1700000000000,"stateDir":"/state","stateId":""}"#,
            None,
        ),
        (
            "full record",
            r#"{"pid":17,"version":"1.2.3","socketPath":"/tmp/ccting.sock","startedAt":1700000000000,"stateDir":"/state","stateId":"abc"}"#,
            Some(expected()),
        ),
        (
            "extra keys ignored",
            r#"{"pid":17,"version":"1.2.3","socketPath":"/tmp/ccting.sock","startedAt":1700000000000,"stateDir":"/state","stateId":"abc","owner":"other","port":9}"#,
            Some(expected()),
        ),
        (
            "surrounding whitespace trimmed",
            " \n {\"pid\":17,\"version\":\"1.2.3\",\"socketPath\":\"/tmp/ccting.sock\",\"startedAt\":1700000000000,\"stateDir\":\"/state\",\"stateId\":\"abc\"}\n\t ",
            Some(expected()),
        ),
    ];
    let failed: Vec<String> = rows
        .iter()
        .filter_map(|(case, raw, want)| {
            let got = ServerLock::decode(raw);
            (got != *want).then(|| format!("{case}: expected {want:?}, got {got:?}"))
        })
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
}
