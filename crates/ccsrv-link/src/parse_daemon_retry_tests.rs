use crate::{parse_daemon_retry, DaemonRetry};
use std::time::Duration;

type Case = (Option<&'static str>, Option<&'static str>, Option<(u64, u64)>);

#[test]
fn parse_daemon_retry_cases() {
    let cases: [Case; 14] = [
        (None, None, Some((5000, 300000))),
        (Some("0"), None, None),
        (Some("0"), Some("1000"), None),
        (Some("-1"), Some("-1"), Some((5000, 300000))),
        (Some("abc"), Some("abc"), Some((5000, 300000))),
        (Some("NaN"), Some("nan"), Some((5000, 300000))),
        (Some("inf"), Some("-inf"), Some((5000, 300000))),
        (Some("2500.9"), None, Some((2500, 300000))),
        (Some("0.5"), None, None),
        (Some("1e3"), None, Some((1000, 300000))),
        (None, Some("60000"), Some((5000, 60000))),
        (None, Some("1000"), Some((5000, 5000))),
        (Some("10000"), Some("5000"), Some((10000, 10000))),
        (Some("1000"), Some("4000"), Some((1000, 4000))),
    ];
    for (base, max, expected) in cases {
        let want = expected.map(|(base, max)| DaemonRetry {
            base: Duration::from_millis(base),
            max: Duration::from_millis(max),
        });
        assert_eq!(parse_daemon_retry(base, max), want, "base={base:?} max={max:?}");
    }
}
