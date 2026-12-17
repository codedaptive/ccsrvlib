//! The proxy's retry settings from its environment.

use super::DaemonRetry;
use std::time::Duration;

/// The fork's defaults: 5 s, doubling up to 5 minutes.
const BASE_MS: u64 = 5_000;
const MAX_MS: u64 = 300_000;

/// The proxy's backoff from `CCTING_DAEMON_RETRY_MS` (`base`) and `CCTING_DAEMON_RETRY_MAX_MS` (`max`), as
/// the fork's: a value unset or not a non-negative number takes its default; a base of `0` turns retrying off
/// (None); the longest wait is never shorter than the first.
pub fn parse_daemon_retry(base: Option<&str>, max: Option<&str>) -> Option<DaemonRetry> {
    let ms = |raw: Option<&str>, default: u64| {
        raw.and_then(|r| r.parse::<f64>().ok())
            .filter(|n| n.is_finite() && *n >= 0.0)
            .map_or(default, |n| n.floor() as u64)
    };
    let base = ms(base, BASE_MS);
    let max = ms(max, MAX_MS).max(base);
    (base > 0).then(|| DaemonRetry {
        base: Duration::from_millis(base),
        max: Duration::from_millis(max),
    })
}
