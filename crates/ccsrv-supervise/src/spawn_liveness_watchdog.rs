//! The liveness watchdog.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Starts the liveness watchdog, the fork's main-thread watchdog in this process's terms: a heartbeat thread
/// calls `beat` (which must pass through the state every request needs: the open-project table, the proxy's
/// link) and sleeps `timeout / 5` (clamped to 50 ms-2 s) after each call; a watcher thread sleeps the same
/// interval and calls `on_wedged` at most once, with how long the heartbeat has been silent, when that exceeds
/// `timeout`. A deadlock on that state stops the heartbeat and leaves every request hanging forever, with no
/// other way out; the caller kills the process so a fresh one can start. The default timeout (60 s,
/// `liveness_timeout`) is meant to sit far above any legitimate hold of that state; a `beat` that runs, or a
/// heartbeat descheduled, past `timeout` can fire it all the same, if the watcher reads the silence first.
pub fn spawn_liveness_watchdog(
    timeout: Duration,
    beat: impl Fn() + Send + 'static,
    on_wedged: impl FnOnce(Duration) + Send + 'static,
) {
    let every = (timeout / 5).clamp(Duration::from_millis(50), Duration::from_secs(2));
    let start = Instant::now();
    let last = Arc::new(AtomicU64::new(0));
    let beaten = last.clone();
    std::thread::spawn(move || loop {
        beat();
        beaten.store(start.elapsed().as_millis() as u64, Ordering::SeqCst);
        std::thread::sleep(every);
    });
    std::thread::spawn(move || loop {
        std::thread::sleep(every);
        let now = start.elapsed().as_millis() as u64;
        if let Some(silent) = silence_past_timeout(timeout, last.load(Ordering::SeqCst), now) {
            on_wedged(silent);
            return;
        }
    });
}

/// Returns silence strictly past the timeout, saturating a future beat to zero.
fn silence_past_timeout(
    timeout: Duration,
    last_beat_ms: u64,
    now_ms: u64,
) -> Option<Duration> {
    let silence = Duration::from_millis(now_ms.saturating_sub(last_beat_ms));
    (silence > timeout).then_some(silence)
}
