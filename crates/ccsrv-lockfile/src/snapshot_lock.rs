//! Reading a lock once.

use super::file_identity::file_identity;
use super::LockSnapshot;
use std::io::{ErrorKind, Read};
use std::path::Path;

/// The lock at `path` as one `LockSnapshot` (bytes and file identity through the same handle), None when there
/// is no lock. Off unix the identity is `0:0`, so two snapshots compare by their bytes alone. Any other
/// failure (a directory, no permission) is an error, and callers fail closed on it: a lock that cannot be
/// read is never judged stale.
pub fn snapshot_lock(path: &Path) -> std::io::Result<Option<LockSnapshot>> {
    let mut file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let (dev, ino) = file_identity(&file.metadata()?);
    let mut raw = String::new();
    file.read_to_string(&mut raw)?;
    Ok(Some(LockSnapshot { raw, dev, ino }))
}
