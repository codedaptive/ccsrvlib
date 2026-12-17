//! The parent-pid watchdog thread.

use super::supervision_lost_reason;
use ::ccsrv_process::is_process_alive;
use std::time::Duration;

/// Starts a thread that every `poll` checks whether this process has lost its parent (`original`, captured
/// at startup) or its host (`host`), and calls `on_lost` with the reason once it has, then ends. It catches a
/// host killed outright, which never closes the launcher's stdin, so the launcher would otherwise live on.
/// `current_ppid` reads the parent pid now (`getppid` in the binary).
pub fn spawn_ppid_watchdog(
    original: u32,
    host: Option<u32>,
    poll: Duration,
    current_ppid: fn() -> u32,
    on_lost: impl FnOnce(String) + Send + 'static,
) {
    std::thread::spawn(move || loop {
        std::thread::sleep(poll);
        if let Some(reason) =
            supervision_lost_reason(original, current_ppid(), host, &is_process_alive)
        {
            on_lost(reason);
            return;
        }
    });
}
