//! The outcome of trying to take the server lock.

use super::ServerLock;

/// What `acquire_server_lock` found: the lock is this process's now, or another candidate holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockAcquire {
    /// The lock file now holds this process's record; it may become the server.
    Acquired,
    /// The lock file existed. `existing` is its record (None when it is unreadable or incomplete) and
    /// `contents` its exact text (None when unreadable), so a later clear can check it still holds that text.
    Taken {
        existing: Option<ServerLock>,
        contents: Option<String>,
    },
}
