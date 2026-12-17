//! The running HTTP side of one machine server.

use std::collections::HashMap;
use std::net::TcpStream;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// The machine server's MCP HTTP listener on 127.0.0.1:`port` (`start_http_listener`), ended by `stop`.
pub struct HttpListener {
    /// The port it listens on: the recorded one.
    pub port: u16,
    /// The connections being served, by number, so `stop` can shut them.
    pub(super) connections: Arc<Mutex<HashMap<u64, TcpStream>>>,
    /// The accept loop, joined by `stop`.
    pub(super) thread: Option<JoinHandle<()>>,
    /// Set by `stop` (and by whatever else shares it) to end the accept loop.
    pub(super) stopping: Arc<AtomicBool>,
}
