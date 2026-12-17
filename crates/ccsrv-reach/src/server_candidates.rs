//! The sockets a launcher tries.

use ccsrv_server_lock::ServerLock;
use ccsrv_state::ServerPaths;
use std::path::PathBuf;

/// The sockets to try, in order, as the fork's launcher: the one the lock names first (the server may have
/// bound a fallback, or the state dir by another spelling), then the state dir's candidates, each once. A
/// lock naming another state dir's identity (one copied here with its source's lock) is not followed.
pub fn server_candidates(paths: &ServerPaths) -> Vec<PathBuf> {
    let locked = std::fs::read_to_string(&paths.pid_file)
        .ok()
        .and_then(|raw| ServerLock::decode(&raw))
        .filter(|lock| lock.state_id == paths.state_id && !lock.socket_path.is_empty())
        .map(|lock| PathBuf::from(lock.socket_path));
    let mut candidates: Vec<PathBuf> = locked.into_iter().collect();
    for socket in &paths.sockets {
        if !candidates.contains(socket) {
            candidates.push(socket.clone());
        }
    }
    candidates
}
