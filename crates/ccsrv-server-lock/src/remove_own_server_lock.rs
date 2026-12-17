//! Removing the lock on the way out.

use super::ServerLock;
use std::path::Path;

/// Removes `pid_file` if its record names `pid`, so a server that is stopping never removes the lock of one
/// that took over meanwhile. Best effort: the server is exiting, and a failure leaves a lock whose dead pid
/// marks it stale.
pub fn remove_own_server_lock(pid_file: &Path, pid: u32) {
    let ours = std::fs::read_to_string(pid_file)
        .ok()
        .and_then(|raw| ServerLock::decode(&raw))
        .is_some_and(|lock| lock.pid == pid);
    if ours {
        let _ = std::fs::remove_file(pid_file);
    }
}
