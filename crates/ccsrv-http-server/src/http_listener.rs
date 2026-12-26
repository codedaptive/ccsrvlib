use super::Drain;
use std::collections::HashMap;
use std::net::TcpStream;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

pub struct HttpListener {
    pub port: u16,
    pub drain: Drain,
    pub(super) connections: Arc<Mutex<HashMap<u64, TcpStream>>>,
    pub(super) thread: Option<JoinHandle<()>>,
    pub(super) stopping: Arc<AtomicBool>,
}
