//! The server's accept loop.

use super::{serve_connection, Accepting, ClientEntry, ConnectionHandler};
use ccsrv_ready::{listener_ready, lock_ignoring_poison, ACCEPT_RETRY};
use ccsrv_local::{LocalListener, LocalStream};
use std::io::ErrorKind;
use std::sync::atomic::Ordering;

/// Accepts connections until `stopping` is set, serving each on a thread of its own and keeping a handle to it
/// in `clients` while it is served. The listener is polled with a bounded wait (`listener_ready`), so a stop is
/// seen even when no connection arrives.
pub fn accept_connections<H: ConnectionHandler>(listener: LocalListener, shared: Accepting<H>) {
    if listener.set_nonblocking(true).is_err() {
        return;
    }
    let mut next = 0u64;
    while !shared.stopping.load(Ordering::SeqCst) {
        if !listener_ready(&listener, &shared.stopping) {
            continue;
        }
        let Some(stream) = accept_stream(&listener, &shared) else {
            continue;
        };
        let Ok(handle) = stream.try_clone() else {
            continue;
        };
        next += 1;
        let id = next;
        let entry = ClientEntry {
            stream: handle,
            peers: None,
        };
        lock_ignoring_poison(&shared.clients).insert(id, entry);
        let (handler, clients) = (shared.handler.clone(), shared.clients.clone());
        let hello = shared.hello_line.clone();
        std::thread::spawn(move || {
            let known = |peers: Option<&H::Peers>| {
                if let Some(client) = lock_ignoring_poison(&clients).get_mut(&id) {
                    client.peers = peers.cloned();
                }
            };
            let _ = serve_connection(stream, &*handler, &hello, &known);
            lock_ignoring_poison(&clients).remove(&id);
        });
    }
}

/// One accepted stream, made blocking again, or None on WouldBlock, on stop, or after an accept error (which
/// pauses for `ACCEPT_RETRY` first).
fn accept_stream<H: ConnectionHandler>(listener: &LocalListener, shared: &Accepting<H>) -> Option<LocalStream> {
    let stream = listener.accept();
    if shared.stopping.load(Ordering::SeqCst) {
        return None;
    }
    match stream {
        Ok((stream, _)) => {
            stream.set_nonblocking(false).ok()?;
            Some(stream)
        }
        Err(error) if error.kind() == ErrorKind::WouldBlock => None,
        Err(_) => {
            std::thread::sleep(ACCEPT_RETRY);
            None
        }
    }
}
