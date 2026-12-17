//! Pids for tests: one that is surely dead.

use std::process::Command;

/// The pid of a child that has exited and been reaped: no process has it (until the OS reuses it, which a
/// test's few milliseconds do not reach).
pub fn dead_pid() -> u32 {
    let mut child = exits_at_once().spawn().expect("spawn a child that exits");
    let pid = child.id();
    child.wait().expect("wait for the child");
    pid
}

/// A child that exits at once with status 0: `true` on unix.
#[cfg(not(windows))]
fn exits_at_once() -> Command {
    Command::new("true")
}

/// A child that exits at once with status 0: `cmd /C exit 0`, since cmd.exe is on every Windows and `true` is not.
#[cfg(windows)]
fn exits_at_once() -> Command {
    let mut command = Command::new("cmd");
    command.args(["/C", "exit 0"]);
    command
}
