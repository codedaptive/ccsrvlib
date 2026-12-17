//! This process's parent pid, for the parent-pid watchdog.

/// The pid of this process's parent now, read by host-lock's `parent_pid`. On POSIX a process whose parent dies
/// is re-parented, so the value changes then: what the parent-pid watchdog compares. On Windows it never changes,
/// so the watchdog there checks the original parent's liveness (`supervision_lost_reason`).
pub fn current_parent_pid() -> u32 {
    ::ccsrv_process::parent_pid()
}
