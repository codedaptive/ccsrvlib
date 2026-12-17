//! Removing a lock judged stale.

use super::{snapshot_lock, with_takeover_guard, LockRemoval, LockSnapshot};
use std::io::ErrorKind;
use std::path::Path;

/// Removes `lock` if it is still exactly the file `judged` was read from (same bytes, same file), under the
/// takeover guard, as the fork's `removeLockIfUnchanged`: between a taker's judgement and its unlink another
/// taker may have replaced the stale lock with a fresh one, which must survive. A caller judges from one
/// `snapshot_lock` and never re-reads to judge.
pub fn remove_lock_if_unchanged(lock: &Path, judged: &LockSnapshot) -> LockRemoval {
    let removal = with_takeover_guard(lock, || match snapshot_lock(lock) {
        Ok(None) => LockRemoval::Gone,
        Ok(Some(now)) if &now == judged => match std::fs::remove_file(lock) {
            Ok(()) => LockRemoval::Removed,
            Err(e) if e.kind() == ErrorKind::NotFound => LockRemoval::Gone,
            Err(_) => LockRemoval::Changed,
        },
        _ => LockRemoval::Changed,
    });
    removal.unwrap_or(LockRemoval::Busy)
}
