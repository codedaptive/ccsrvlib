//! `HostDaemon::bind`: taking the server lock and binding the socket.

use super::{
    acquire_server_lock, bind_first_usable_socket, refresh_server_lock, remove_own_server_lock, BoundServer,
    ConnectionHandler, DaemonStartError, HostDaemon, LockAcquire, ServerHello, ServerLock, ServerPaths, ToolId,
};

impl<H: ConnectionHandler> HostDaemon<H> {
    /// Takes the state dir's lock (`acquire_server_lock`; LockHeld when another server holds it), binds the first
    /// usable socket and rewrites the lock with the socket bound, so a launcher reading the lock finds this
    /// server's socket. Any failure after the lock is taken removes it again. `started_at` is the wall clock in
    /// milliseconds, as written in the lock.
    pub fn bind(
        tool: &ToolId,
        paths: &ServerPaths,
        version: &str,
        started_at: u64,
    ) -> Result<BoundServer, DaemonStartError> {
        let first = paths
            .sockets
            .first()
            .ok_or_else(|| DaemonStartError::Failed("No socket path for the state dir.".to_string()))?;
        let mut lock = ServerLock {
            pid: std::process::id(),
            version: version.to_string(),
            socket_path: first.to_string_lossy().into_owned(),
            started_at,
            state_dir: paths.state_dir.to_string_lossy().into_owned(),
            state_id: paths.state_id.clone(),
        };
        let pid_file = paths.pid_file.clone();
        let acquired =
            acquire_server_lock(&pid_file, &lock).map_err(|e| DaemonStartError::Failed(e.to_string()))?;
        if let LockAcquire::Taken { existing, contents } = acquired {
            return Err(DaemonStartError::LockHeld { existing, contents });
        }
        let initial = lock.encode();
        let (listener, bound) = match bind_first_usable_socket(tool, &paths.sockets) {
            Ok(bound) => bound,
            Err(e) => {
                remove_own_server_lock(&pid_file, lock.pid);
                return Err(DaemonStartError::Failed(format!("Cannot listen on the server socket: {e}")));
            }
        };
        lock.socket_path = bound.to_string_lossy().into_owned();
        if let Err(e) = refresh_server_lock(&pid_file, &initial, &lock) {
            remove_own_server_lock(&pid_file, lock.pid);
            #[cfg(unix)]
            let _ = std::fs::remove_file(&bound);
            return Err(DaemonStartError::Failed(e.to_string()));
        }
        let hello = ServerHello {
            version: version.to_string(),
            pid: lock.pid,
            socket_path: lock.socket_path.clone(),
            protocol: 1,
        };
        Ok(BoundServer {
            tool: *tool,
            listener,
            socket_path: bound,
            pid_file,
            lock,
            hello,
        })
    }
}
