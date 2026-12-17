//! The record in the server's lock file.

use serde::{Deserialize, Serialize};

/// What `<state>/server.pid` holds, as the fork's `ServerLockInfo` (same JSON keys, so a person reading the
/// file, or the fork's own tools, see the same record): the server's pid and version, the socket it bound,
/// when it started (ms since the epoch), and the state dir it serves, by path for display and by identity for
/// judging (a state dir copied with its lock carries a record naming another identity).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerLock {
    pub pid: u32,
    pub version: String,
    pub socket_path: String,
    pub started_at: u64,
    pub state_dir: String,
    pub state_id: String,
}
