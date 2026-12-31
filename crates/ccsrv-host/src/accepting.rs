use super::{ClientEntry, ConnectionHandler, Drain};
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

pub struct Accepting<H: ConnectionHandler> {
    pub handler: Arc<H>,
    pub hello_line: String,
    pub stopping: Arc<AtomicBool>,
    pub drain: Drain,
    pub clients: Arc<Mutex<HashMap<u64, ClientEntry<H::Peers>>>>,
}
