//! `DaemonStartError` as text.

use super::DaemonStartError;
use std::fmt;

impl fmt::Display for DaemonStartError {
    /// "Another server (pid <n>) already holds the lock" (`unknown` without a readable record), or the
    /// failure's message.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DaemonStartError::LockHeld { existing, .. } => match existing {
                Some(lock) => write!(
                    f,
                    "Another server (pid {}) already holds the lock",
                    lock.pid
                ),
                None => write!(f, "Another server (pid unknown) already holds the lock"),
            },
            DaemonStartError::Failed(why) => write!(f, "{why}"),
        }
    }
}
