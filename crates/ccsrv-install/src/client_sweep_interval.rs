//! How often the server sweeps for dead clients.

use std::time::Duration;

/// The fork's default: every 30 seconds.
const DEFAULT: Duration = Duration::from_secs(30);

/// The dead-client sweep interval from `CCTING_DAEMON_CLIENT_SWEEP_MS` (`raw`), as the fork's: unset, empty,
/// negative or not a number gives 30 s; a fraction is truncated to whole milliseconds; `0` turns the sweep off
/// (None).
pub fn client_sweep_interval(raw: Option<&str>) -> Option<Duration> {
    let Some(ms) = raw
        .filter(|r| !r.is_empty())
        .and_then(|r| r.parse::<f64>().ok())
    else {
        return Some(DEFAULT);
    };
    if !ms.is_finite() || ms < 0.0 {
        return Some(DEFAULT);
    }
    let ms = ms.floor() as u64;
    (ms > 0).then(|| Duration::from_millis(ms))
}
