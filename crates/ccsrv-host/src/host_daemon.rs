//! The machine server's own part: its lock, its socket, its accept loop and the clients it serves.

use super::{ClientEntry, ConnectionHandler, ServerLock, ToolId};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// A running server: one per state dir, holding its lock and serving its socket with `H`. A tool's own server
/// type holds one and adds what the tool runs beside it (an engine, timers, an HTTP listener). Built in two
/// steps, `HostDaemon::bind` then `BoundServer::serve`, so the tool can start its own parts between taking the
/// lock and accepting connections; stopped in three (`begin_stop`, `close_clients`, `finish_stop`), so it can
/// stop its own parts in between.
pub struct HostDaemon<H: ConnectionHandler> {
    pub tool: ToolId,
    pub socket_path: PathBuf,
    pub pid_file: PathBuf,
    pub lock: ServerLock,
    pub handler: Arc<H>,
    pub(crate) stopping: Arc<AtomicBool>,
    pub(crate) install_change: Arc<Mutex<Option<String>>>,
    pub(crate) clients: Arc<Mutex<HashMap<u64, ClientEntry<H::Peers>>>>,
    pub(crate) threads: Mutex<Vec<JoinHandle<()>>>,
}
