use super::{remove_own_server_lock, ConnectionHandler, HostDaemon};
use ccsrv_ready::lock_ignoring_poison;

impl<H: ConnectionHandler> HostDaemon<H> {
    pub fn finish_stop(&self) {
        let threads = std::mem::take(&mut *lock_ignoring_poison(&self.threads));
        for thread in threads {
            let _ = thread.join();
        }
        remove_own_server_lock(&self.pid_file, self.lock.pid);
        #[cfg(unix)]
        let _ = std::fs::remove_file(&self.socket_path);
    }
}
