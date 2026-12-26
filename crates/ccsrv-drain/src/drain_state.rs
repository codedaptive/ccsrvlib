use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};

use crate::CloseReason;

pub(crate) type Closer = Arc<dyn Fn(CloseReason) + Send + Sync>;

pub(crate) struct Conn {
    pub(crate) in_flight: usize,
    pub(crate) close: Closer,
}

#[derive(Default)]
pub(crate) struct Ledger {
    pub(crate) draining: bool,
    pub(crate) cancelled: bool,
    pub(crate) total: usize,
    pub(crate) next_id: u64,
    pub(crate) connections: HashMap<u64, Conn>,
}

#[derive(Default)]
pub(crate) struct DrainState {
    pub(crate) ledger: Mutex<Ledger>,
    pub(crate) changed: Condvar,
}
