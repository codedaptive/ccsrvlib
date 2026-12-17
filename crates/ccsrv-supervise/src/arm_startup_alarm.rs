//! The startup-handshake alarm.

use super::HeardInput;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// Arms the fork's never-initialized backstop on a session's `input` and returns the input to serve from: when
/// no byte has arrived within `timeout`, `on_abandoned` runs (once). A host that kills the launcher chain during
/// startup but keeps the pipes open never closes stdin, and a parent-pid watchdog that saw no parent change
/// misses it too; a session nobody has spoken to in that long is serving no one. After the first byte the
/// alarm is disarmed for good: a quiet but live session is the watchdog's and stdin's business. None arms
/// nothing. The detached server, which has no stdin, never arms it.
pub fn arm_startup_alarm<R>(
    input: R,
    timeout: Option<Duration>,
    on_abandoned: impl FnOnce() + Send + 'static,
) -> HeardInput<R> {
    let heard = Arc::new(AtomicBool::new(false));
    if let Some(timeout) = timeout {
        let watched = heard.clone();
        std::thread::spawn(move || {
            std::thread::sleep(timeout);
            if !watched.load(Ordering::SeqCst) {
                on_abandoned();
            }
        });
    }
    HeardInput {
        inner: input,
        heard,
    }
}
