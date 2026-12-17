//! Rewriting the lock after the bind.

use super::ServerLock;
use ::ccsrv_lockfile::write_exclusive_temp;
use std::io::ErrorKind;
use std::path::Path;

/// Replaces the record in `pid_file` with `lock` (which names the socket actually bound) only while the file
/// still holds exactly `initial`, the text this process wrote when it took the lock, as the fork's
/// `refreshDaemonLock`: the new record goes to a private temp file and is renamed over, so readers see the old
/// record or the new one, never a partial one. `Err` (the record changed: another process owns the lock now,
/// or a write failed) means this process must not serve.
pub fn refresh_server_lock(
    pid_file: &Path,
    initial: &str,
    lock: &ServerLock,
) -> std::io::Result<()> {
    let tmp = write_exclusive_temp(pid_file, &lock.encode())?;
    let replaced = match std::fs::read_to_string(pid_file) {
        Ok(current) if current == initial => std::fs::rename(&tmp, pid_file),
        Ok(_) => Err(std::io::Error::new(
            ErrorKind::Other,
            "Lost server lock ownership after binding.",
        )),
        Err(e) => Err(e),
    };
    let _ = std::fs::remove_file(&tmp);
    replaced
}
