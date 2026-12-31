use super::{close_gently, serve_connection, Accepting, ClientEntry, CloseReason, ConnectionHandler, Drain};
use ccsrv_local::{LocalListener, LocalStream};
use ccsrv_ready::{listener_ready, lock_ignoring_poison, ACCEPT_RETRY};
use std::io::ErrorKind;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

pub fn accept_connections<H: ConnectionHandler>(listener: LocalListener, shared: Accepting<H>) {
    if listener.set_nonblocking(true).is_err() {
        return;
    }
    let mut next = 0u64;
    while !shared.stopping.load(Ordering::SeqCst) && !shared.drain.is_draining() {
        if !listener_ready(&listener, &shared.stopping) {
            continue;
        }
        let Some(stream) = accept_stream(&listener, &shared) else {
            continue;
        };
        if shared.drain.is_draining() {
            continue;
        }
        let (Ok(handle), Ok(closing)) = (stream.try_clone(), stream.try_clone()) else {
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
        let (hello, drain) = (shared.hello_line.clone(), shared.drain.clone());
        std::thread::spawn(move || {
            let known = |peers: Option<&H::Peers>| {
                if let Some(client) = lock_ignoring_poison(&clients).get_mut(&id) {
                    client.peers = peers.cloned();
                }
            };
            let _ = drain.serve_connection(connection_closer(closing, drain.clone()), || {
                serve_connection(stream, &*handler, &hello, &known, drain.is_draining())
            });
            lock_ignoring_poison(&clients).remove(&id);
        });
    }
}

fn connection_closer(closing: LocalStream, drain: Drain) -> impl Fn(CloseReason) {
    move |reason| match reason {
        CloseReason::Idle => close_gently(&closing, None),
        CloseReason::Limit => {}
        CloseReason::Cut => {
            let deadline = Some(Instant::now() + drain.cancel_grace().unwrap_or(Duration::ZERO));
            match closing.try_clone() {
                Ok(stream) => {
                    std::thread::spawn(move || close_gently(&stream, deadline));
                }
                Err(_) => close_gently(&closing, deadline),
            }
        }
    }
}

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
