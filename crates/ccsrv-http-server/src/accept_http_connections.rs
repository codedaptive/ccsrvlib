use super::{serve_http_connection, HttpApp, HttpShared};
use ccsrv_ready::{listener_ready, lock_ignoring_poison, ACCEPT_RETRY};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub fn accept_http_connections<A: HttpApp>(
    listener: TcpListener,
    shared: Arc<HttpShared<A>>,
    connections: Arc<Mutex<HashMap<u64, TcpStream>>>,
    stopping: Arc<AtomicBool>,
) {
    if listener.set_nonblocking(true).is_err() {
        return;
    }
    let mut next = 0u64;
    while !stopping.load(Ordering::SeqCst) && !shared.drain.is_draining() {
        if !listener_ready(&listener, &stopping) {
            continue;
        }
        let Some(stream) = accept_stream(&listener, &stopping) else {
            continue;
        };
        if shared.drain.is_draining() {
            break;
        }
        let Ok(handle) = stream.try_clone() else {
            continue;
        };
        next += 1;
        let id = next;
        lock_ignoring_poison(&connections).insert(id, handle);
        let (shared, connections) = (shared.clone(), connections.clone());
        std::thread::spawn(move || {
            let _ = serve_http_connection(stream, &shared);
            lock_ignoring_poison(&connections).remove(&id);
        });
    }
}

fn accept_stream(listener: &TcpListener, stopping: &AtomicBool) -> Option<TcpStream> {
    let stream = listener.accept();
    if stopping.load(Ordering::SeqCst) {
        return None;
    }
    match stream {
        Ok((stream, _)) => {
            // macOS inherits O_NONBLOCK from the listener; serving requires blocking stream I/O.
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
