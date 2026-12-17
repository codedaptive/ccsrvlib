//! Clearing a server lock judged stale.

use super::ServerLock;
use ::ccsrv_process::is_process_alive;
use ::ccsrv_lockfile::remove_lock_if_unchanged;
use ::ccsrv_lockfile::snapshot_lock;
use ::ccsrv_lockfile::LockRemoval;
use std::path::Path;

/// Removes the server lock at `pid_file` when it still holds exactly `expected` (the text the caller judged)
/// and its holder is not alive, as the fork's `clearStaleDaemonLock`; true when no lock is there now. A
/// record that cannot be decoded is stale. `allow_live_pid` lets a live pid's lock go, for a caller that has
/// disproved the holder (its socket hello did not match the record, or the record names another state dir).
/// The removal itself runs under the takeover guard, against the snapshot judged here.
pub fn clear_stale_server_lock(pid_file: &Path, expected: &str, allow_live_pid: bool) -> bool {
    let snapshot = match snapshot_lock(pid_file) {
        Ok(None) => return true,
        Ok(Some(snapshot)) => snapshot,
        Err(_) => return false,
    };
    if snapshot.raw != expected {
        return false;
    }
    if let Some(lock) = ServerLock::decode(&snapshot.raw) {
        if !allow_live_pid && lock.pid > 0 && is_process_alive(lock.pid) {
            return false;
        }
    }
    matches!(
        remove_lock_if_unchanged(pid_file, &snapshot),
        LockRemoval::Removed | LockRemoval::Gone
    )
}
