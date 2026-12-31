use super::{close_gently, ConnectionHandler, HostDaemon};
use ccsrv_local::LocalStream;
use ccsrv_ready::lock_ignoring_poison;
use std::time::{Duration, Instant};

impl<H: ConnectionHandler> HostDaemon<H> {
    pub fn close_clients(&self, close_wait: Duration) {
        let clients: Vec<LocalStream> = {
            let mut map = lock_ignoring_poison(&self.clients);
            map.drain().map(|(_, c)| c.stream).collect()
        };
        std::thread::scope(|scope| {
            for stream in clients {
                scope.spawn(move || close_gently(&stream, Some(Instant::now() + close_wait)));
            }
        });
        let _ = LocalStream::connect(&self.socket_path);
    }
}
