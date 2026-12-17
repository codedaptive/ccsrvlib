//! Stopping a `HostDaemon`, in three steps so the tool can stop its own parts between them.

use super::{remove_own_server_lock, ConnectionHandler, HostDaemon};
use ccsrv_ready::lock_ignoring_poison;
use ccsrv_local::LocalStream;
use std::net::Shutdown;
use std::sync::atomic::Ordering;

impl<H: ConnectionHandler> HostDaemon<H> {
    /// Sets the stop flag. Returns false when the server was already stopping (the caller then does nothing
    /// more). The flag is set under the install-change lock, so an install change is never recorded after a
    /// stop began.
    pub fn begin_stop(&self) -> bool {
        let _install_change = lock_ignoring_poison(&self.install_change);
        !self.stopping.swap(true, Ordering::SeqCst)
    }

    /// Shuts every served connection down and wakes the accept loop with a connection of its own, so it sees
    /// the stop flag at once.
    pub fn close_clients(&self) {
        let clients: Vec<LocalStream> = {
            let mut map = lock_ignoring_poison(&self.clients);
            map.drain().map(|(_, c)| c.stream).collect()
        };
        for stream in clients {
            let _ = stream.shutdown(Shutdown::Both);
        }
        let _ = LocalStream::connect(&self.socket_path);
    }

    /// Joins the server's threads (and those adopted), removes its lock and, on unix, its socket file. A
    /// named pipe leaves no file behind.
    pub fn finish_stop(&self) {
        let threads = std::mem::take(&mut *lock_ignoring_poison(&self.threads));
        for thread in threads {
            let _ = thread.join();
        }
        remove_own_server_lock(&self.pid_file, self.lock.pid);
        #[cfg(unix)]
        let _ = std::fs::remove_file(&self.socket_path);
    }

    /// All three steps, for a server with no parts of its own to stop.
    pub fn stop(&self) {
        if self.begin_stop() {
            self.close_clients();
            self.finish_stop();
        }
    }
}
