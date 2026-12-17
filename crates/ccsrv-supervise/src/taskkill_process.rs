//! Ending a process off unix, where there is no signal to send it.

use std::process::{Command, Stdio};

/// Ends `pid` with `taskkill /PID <pid> /F` (TerminateProcess), the command the fork uses on Windows both for a
/// server that will not stop and for a wedged process. Its output is discarded and its failure (a pid that has
/// exited meanwhile) is ignored.
pub fn taskkill_process(pid: u32) {
    let _ = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/F"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
