//! `ServerLock::decode`.

use super::ServerLock;

impl ServerLock {
    /// The record in a lock file's text, or None for anything that is not a complete one (empty, not JSON, a
    /// field missing or of the wrong type, an empty `stateId`): the caller sees no server there. Extra keys
    /// are ignored.
    pub fn decode(raw: &str) -> Option<ServerLock> {
        let lock: ServerLock = serde_json::from_str(raw.trim()).ok()?;
        (!lock.state_id.is_empty()).then_some(lock)
    }
}
