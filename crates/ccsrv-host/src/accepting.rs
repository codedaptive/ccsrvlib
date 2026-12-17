//! What every connection of one server shares.

use super::{ClientEntry, ConnectionHandler};
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

/// The accept loop's state (`accept_connections`): the tool's handler, the server hello every connection gets,
/// the stop flag, and the connections being served (with each client's hello once read).
pub struct Accepting<H: ConnectionHandler> {
    pub handler: Arc<H>,
    pub hello_line: String,
    pub stopping: Arc<AtomicBool>,
    pub clients: Arc<Mutex<HashMap<u64, ClientEntry<H::Peers>>>>,
}
