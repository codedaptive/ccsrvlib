use super::{StopFailure, StopWhy};

#[test]
fn a_stop_failure_names_what_a_person_acts_on() {
    let rows = [
        (
            StopWhy::NoStopMethod {
                version: "0.9.3".into(),
                pid: 4711,
            },
            ["0.9.3", "4711"],
            None,
        ),
        (
            StopWhy::NotStopped {
                pid: 4712,
                pid_file: "/state/server.pid".into(),
            },
            ["4712", "/state/server.pid"],
            None,
        ),
        (
            StopWhy::NoReply { pid: 4713 },
            ["4713", "server/stop"],
            Some("own stop command"),
        ),
    ];
    let mut failed = Vec::new();
    for (why, tokens, forbidden) in rows {
        let text = StopFailure { label: "Ting", why }.to_string();
        for token in tokens {
            if !text.contains(token) {
                failed.push(format!("{token} is missing from: {text}"));
            }
        }
        if let Some(token) = forbidden.filter(|token| text.contains(token)) {
            failed.push(format!("{token} does not belong in: {text}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
