use super::{close_gently, remove_own_server_lock, ConnectionHandler, HostDaemon};
use ccsrv_local::LocalStream;
use ccsrv_ready::lock_ignoring_poison;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

impl<H: ConnectionHandler> HostDaemon<H> {
    /// Sets the stop flag. Returns false when the server was already stopping (the caller then does nothing
    /// more). The flag is set under the install-change lock, so an install change is never recorded after a
    /// stop began.
    pub fn begin_stop(&self) -> bool {
        let _install_change = lock_ignoring_poison(&self.install_change);
        !self.stopping.swap(true, Ordering::SeqCst)
    }

    pub fn close_clients(&self, close_wait: Duration) {
        let clients: Vec<LocalStream> = {
            let mut map = lock_ignoring_poison(&self.clients);
            map.drain().map(|(_, c)| c.stream).collect()
        };
        let deadline = Instant::now() + close_wait;
        for stream in clients {
            close_gently(&stream, Some(deadline));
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

    pub fn stop(&self, close_wait: Duration) {
        if self.begin_stop() {
            self.close_clients(close_wait);
            self.finish_stop();
        }
    }
}
