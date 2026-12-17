//! How long a session may wait for its first byte.

use std::time::Duration;

/// The fork's default: 15 minutes. Hosts send `initialize` within milliseconds of the launch, so only a process
/// nobody talks to ever reaches it.
const DEFAULT: Duration = Duration::from_secs(900);

/// The startup-handshake timeout from `CCTING_STARTUP_HANDSHAKE_TIMEOUT_MS` (`raw`), as the fork's: unset,
/// empty or not a number gives 15 minutes; zero or less turns the alarm off (None); a fraction is truncated to
/// whole milliseconds.
pub fn startup_handshake_timeout(raw: Option<&str>) -> Option<Duration> {
    let Some(ms) = raw
        .filter(|r| !r.is_empty())
        .and_then(|r| r.parse::<f64>().ok())
    else {
        return Some(DEFAULT);
    };
    if !ms.is_finite() {
        return Some(DEFAULT);
    }
    (ms >= 1.0).then(|| Duration::from_millis(ms.floor() as u64))
}
