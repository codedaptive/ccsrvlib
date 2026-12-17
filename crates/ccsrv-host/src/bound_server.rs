//! A server that holds its lock and socket but does not accept yet.

use super::{ServerHello, ServerLock, ToolId};
use ccsrv_local::LocalListener;
use std::path::PathBuf;

/// What `HostDaemon::bind` returns: the lock taken and refreshed with the bound socket, the listener, and the
/// hello every connection will be sent. `serve` starts accepting; dropping it without serving leaves the lock
/// behind, so call `abandon` instead.
pub struct BoundServer {
    pub tool: ToolId,
    pub listener: LocalListener,
    pub socket_path: PathBuf,
    pub pid_file: PathBuf,
    pub lock: ServerLock,
    pub hello: ServerHello,
}
