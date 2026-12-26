use std::collections::HashMap;

use crate::conn::Conn;

#[derive(Default)]
pub(crate) struct Ledger {
    pub(crate) draining: bool,
    pub(crate) cancelled: bool,
    pub(crate) total: usize,
    pub(crate) next_id: u64,
    pub(crate) connections: HashMap<u64, Conn>,
}
