//! The parent-pid watchdog's poll interval.

use std::time::Duration;

/// Default poll of the parent-pid watchdog, as the fork's.
const DEFAULT_POLL: Duration = Duration::from_millis(5000);

/// The poll interval for a raw `CCTING_PPID_POLL_MS`: unset, empty, not a number or negative gives the
/// default 5 s; `0` is None, the watchdog off (for an embedding that re-parents the process on purpose). As
/// the fork's `parsePpidPollMs`.
pub fn ppid_poll(raw: Option<&str>) -> Option<Duration> {
    let Some(ms) = raw.and_then(|r| r.trim().parse::<f64>().ok()) else {
        return Some(DEFAULT_POLL);
    };
    if !ms.is_finite() || ms < 0.0 {
        return Some(DEFAULT_POLL);
    }
    let ms = ms.floor() as u64;
    (ms > 0).then(|| Duration::from_millis(ms))
}
