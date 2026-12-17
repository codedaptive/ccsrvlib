//! The detached server's wait for SIGTERM, SIGINT or a requested shutdown.
//!
//! On unix it reads the signal `arm_stop_signal`'s handler recorded and restores the default actions through
//! `stop_signal_handler`, which holds the `unsafe`; this file has none. Off unix only a requested shutdown ends
//! the wait.

#[cfg(unix)]
use super::stop_signal_handler::{restore_defaults, RECEIVED};
#[cfg(unix)]
use std::sync::atomic::Ordering;
use std::time::Duration;

/// How often the wait looks for a signal or requested stop.
const POLL: Duration = Duration::from_millis(50);

/// Blocks until SIGTERM, SIGINT or `requested` supplies a stop reason, returning that name or reason. The caller
/// arms first with `arm_stop_signal`; without arming, a signal takes its default action and terminates the
/// process. A signal recorded since arming ends the wait at once. Both default actions are restored before
/// return, so another SIGTERM or SIGINT during shutdown terminates the process.
#[cfg(unix)]
pub fn wait_for_stop_signal(requested: &dyn Fn() -> Option<&'static str>) -> &'static str {
    let reason = loop {
        match RECEIVED.load(Ordering::SeqCst) {
            libc::SIGTERM => break "SIGTERM",
            libc::SIGINT => break "SIGINT",
            _ => {}
        }
        if let Some(reason) = requested() {
            break reason;
        }
        std::thread::sleep(POLL);
    };
    restore_defaults();
    reason
}

/// Blocks until `requested` supplies a stop reason, returning it. Off unix there are no signal handlers to
/// install: the process ends by a requested shutdown or by being killed.
#[cfg(not(unix))]
pub fn wait_for_stop_signal(requested: &dyn Fn() -> Option<&'static str>) -> &'static str {
    loop {
        if let Some(reason) = requested() {
            return reason;
        }
        std::thread::sleep(POLL);
    }
}
