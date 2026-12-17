//! Ending a wedged process.
//!
//! On unix uses `unsafe` twice: libc's `write` to stderr (std's stderr takes a lock a wedged thread may hold) and
//! libc's `kill` with SIGKILL, since std can only signal a process it spawned itself. Off unix it writes through
//! std's stderr and ends the process with `taskkill /F`.

use ccsrv_identity::ToolId;
use std::time::Duration;

/// Says on stderr that `pid` has been unresponsive for `stalled`, then kills it (SIGKILL on unix, `taskkill /F`
/// off unix), as the fork's watchdog child does: a wedged process cannot shut down cleanly, and a fresh one
/// starts on the next launch. On unix the note is written straight to file descriptor 2, without std's stderr
/// lock, which a wedged thread may hold.
pub fn kill_wedged_process(tool: &ToolId, pid: u32, stalled: Duration) {
    let note = format!(
        "[{}] Unresponsive for ~{}s; killing the wedged process so a fresh one can start. Disable with \
         {}=1.\n",
        tool.label,
        stalled.as_secs(),
        tool.env("NO_WATCHDOG")
    );
    #[cfg(unix)]
    {
        // SAFETY: writes `note.len()` bytes from a live buffer to fd 2; a failed write is ignored.
        unsafe { libc::write(2, note.as_ptr().cast(), note.len()) };
        if let Ok(pid) = libc::pid_t::try_from(pid) {
            // SAFETY: kill only sends a signal.
            unsafe { libc::kill(pid, libc::SIGKILL) };
        }
    }
    // Off unix std's stderr carries the note (its lock is taken), and `taskkill_process` ends the process as
    // the fork's `process.kill(pid, 'SIGKILL')` does on Windows (TerminateProcess). Failures are ignored.
    #[cfg(not(unix))]
    {
        use std::io::Write;
        let _ = std::io::stderr().write_all(note.as_bytes());
        super::taskkill_process(pid);
    }
}
