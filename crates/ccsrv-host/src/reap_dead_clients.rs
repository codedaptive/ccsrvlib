//! Closing the connections whose launcher or host has exited.

use super::{peer_is_dead, ClientEntry, ClientPids, ToolId};
use std::collections::HashMap;
use std::net::Shutdown;
use std::sync::Mutex;

/// Removes and shuts down every client whose peers `peer_is_dead` says are gone, logging each; returns how many.
/// A client that sent no hello has no pids and is never reaped.
pub fn reap_dead_clients<P: ClientPids>(
    tool: &ToolId,
    clients: &Mutex<HashMap<u64, ClientEntry<P>>>,
    is_alive: &dyn Fn(u32) -> bool,
) -> usize {
    let mut clients = clients.lock().unwrap_or_else(|e| e.into_inner());
    let dead: Vec<u64> = clients
        .iter()
        .filter(|(_, c)| c.peers.as_ref().is_some_and(|p| peer_is_dead(p, is_alive)))
        .map(|(id, _)| *id)
        .collect();
    for id in &dead {
        if let Some(client) = clients.remove(id) {
            let pid = client.peers.map_or(0, |p| p.pid());
            eprintln!(
                "{} Reaping client with dead peer (pid {pid}); clients={}.",
                tool.log_prefix(),
                clients.len()
            );
            let _ = client.stream.shutdown(Shutdown::Both);
        }
    }
    dead.len()
}
