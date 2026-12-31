use super::{ClientEntry, ConnectionHandler, Drain, ServerLock, ToolId};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

pub struct HostDaemon<H: ConnectionHandler> {
    pub tool: ToolId,
    pub socket_path: PathBuf,
    pub pid_file: PathBuf,
    pub lock: ServerLock,
    pub handler: Arc<H>,
    pub drain: Drain,
    pub(crate) stopping: Arc<AtomicBool>,
    pub(crate) install_change: Arc<Mutex<Option<String>>>,
    pub(crate) clients: Arc<Mutex<HashMap<u64, ClientEntry<H::Peers>>>>,
    pub(crate) threads: Mutex<Vec<JoinHandle<()>>>,
}
