//! Whether a client's launcher or host has exited.

use super::ClientPids;

/// True when the launcher's pid, or its host's when the hello named one, is no longer alive (`is_alive`).
pub fn peer_is_dead(peers: &impl ClientPids, is_alive: &dyn Fn(u32) -> bool) -> bool {
    !is_alive(peers.pid()) || peers.host_pid().is_some_and(|host| !is_alive(host))
}
