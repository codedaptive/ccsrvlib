//! How often the server checks its install.

use super::client_sweep_interval;
use std::time::Duration;

/// Parses `CCTING_DAEMON_INSTALL_CHECK_MS`; `0` disables the check.
pub fn install_check_interval(raw: Option<&str>) -> Option<Duration> {
    // Both timers use the same default and millisecond parsing rules in the fork.
    client_sweep_interval(raw)
}
