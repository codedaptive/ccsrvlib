//! How long the liveness watchdog lets the heartbeat stall.

use std::time::Duration;

/// The fork's default: 60 s, far longer than any legitimate hold of the shared state.
const DEFAULT: Duration = Duration::from_secs(60);

/// The liveness watchdog's timeout, as the fork's: None (off) when `CCTING_NO_WATCHDOG` (`no_watchdog`) is
/// `1`, `true`, `yes` or `on` (any case, trimmed); otherwise `CCTING_WATCHDOG_TIMEOUT_MS` (`raw`) when it is
/// a positive number of milliseconds, else 60 s.
pub fn liveness_timeout(no_watchdog: Option<&str>, raw: Option<&str>) -> Option<Duration> {
    let off = no_watchdog.is_some_and(|v| {
        let v = v.trim().to_ascii_lowercase();
        ["1", "true", "yes", "on"].contains(&v.as_str())
    });
    if off {
        return None;
    }
    let ms = raw
        .and_then(|r| r.parse::<f64>().ok())
        .filter(|ms| ms.is_finite() && *ms >= 1.0);
    Some(ms.map_or(DEFAULT, |ms| Duration::from_millis(ms as u64)))
}
