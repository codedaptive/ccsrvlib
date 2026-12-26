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
        ),
        (
            StopWhy::NotStopped {
                pid: 4712,
                pid_file: "/state/server.pid".into(),
            },
            ["4712", "/state/server.pid"],
        ),
    ];
    let mut failed = Vec::new();
    for (why, tokens) in rows {
        let text = StopFailure { label: "Ting", why }.to_string();
        for token in tokens {
            if !text.contains(token) {
                failed.push(format!("{token} is missing from: {text}"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
