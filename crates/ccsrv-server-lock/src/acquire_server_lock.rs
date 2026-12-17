//! Taking the server lock.

use super::{LockAcquire, ServerLock};
use ::ccsrv_lockfile::create_lock_file;
use std::path::Path;

/// Creates `pid_file` holding `lock`'s record, in one atomic step (`create_lock_file`), as the fork's
/// `tryAcquireDaemonLock`: whoever creates it first holds the lock. An existing lock gives `Taken` with what it
/// holds. `Err` is a failure to write at all.
pub fn acquire_server_lock(pid_file: &Path, lock: &ServerLock) -> std::io::Result<LockAcquire> {
    if create_lock_file(pid_file, &lock.encode())? {
        return Ok(LockAcquire::Acquired);
    }
    let contents = std::fs::read_to_string(pid_file).ok();
    Ok(LockAcquire::Taken {
        existing: contents.as_deref().and_then(ServerLock::decode),
        contents,
    })
}
