//! A bounded wait for a listener to have a connection to accept.

use super::{ListenerReadiness, ACCEPT_RETRY};
use std::io::ErrorKind;
use std::sync::atomic::{AtomicBool, Ordering};

/// Recheck shutdown even when an unlinked socket prevents the stopper's wake connection, without busy waiting.
const STOP_POLL_MS: i32 = 200;

/// Waits up to `STOP_POLL_MS` for `listener` to be readable (`ListenerReadiness`). Returns true only when a
/// connection is pending and `stopping` is still clear after the wait. Timeouts and interrupted waits return
/// false at once; other wait errors pause for `ACCEPT_RETRY` before returning false.
pub fn listener_ready(listener: &impl ListenerReadiness, stopping: &AtomicBool) -> bool {
    let ready = listener.readable_within(STOP_POLL_MS);
    if stopping.load(Ordering::SeqCst) {
        return false;
    }
    match ready {
        Ok(ready) => ready,
        Err(error) if error.kind() == ErrorKind::Interrupted => false,
        Err(_) => {
            std::thread::sleep(ACCEPT_RETRY);
            false
        }
    }
}
