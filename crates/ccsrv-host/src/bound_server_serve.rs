use super::{accept_connections, remove_own_server_lock, Accepting, BoundServer, ConnectionHandler, Drain, HostDaemon};
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

impl BoundServer {
    pub fn serve<H: ConnectionHandler>(self, handler: Arc<H>, drain: Drain) -> HostDaemon<H> {
        let stopping = Arc::new(AtomicBool::new(false));
        let clients = Arc::new(Mutex::new(HashMap::new()));
        let shared = Accepting {
            handler: handler.clone(),
            hello_line: self.hello.to_line(&self.tool),
            stopping: stopping.clone(),
            drain: drain.clone(),
            clients: clients.clone(),
        };
        let listener = self.listener;
        let accept = std::thread::spawn(move || accept_connections(listener, shared));
        HostDaemon {
            tool: self.tool,
            socket_path: self.socket_path,
            pid_file: self.pid_file,
            lock: self.lock,
            handler,
            drain,
            stopping,
            install_change: Arc::new(Mutex::new(None)),
            clients,
            threads: Mutex::new(vec![accept]),
        }
    }

    /// Gives the lock and socket up without serving.
    pub fn abandon(self) {
        remove_own_server_lock(&self.pid_file, self.lock.pid);
        #[cfg(unix)]
        let _ = std::fs::remove_file(&self.socket_path);
    }
}
