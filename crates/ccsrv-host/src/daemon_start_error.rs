//! Why a server could not start.

use super::ServerLock;

/// What `Daemon::start` reports. `LockHeld`: another candidate holds the lock, with its record (`existing`,
/// None when unreadable) and its exact text (`contents`, None when unreadable), so the caller can judge it
/// and clear it only while it still holds that text. `Failed`: anything else (no socket could be bound, the
/// lock could not be written or changed hands), with its message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DaemonStartError {
    LockHeld {
        existing: Option<ServerLock>,
        contents: Option<String>,
    },
    Failed(String),
}
