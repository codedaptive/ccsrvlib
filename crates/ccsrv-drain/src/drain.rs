use std::sync::Arc;

use crate::drain_serve_connection::current_connection;
use crate::drain_state::DrainState;

#[derive(Clone, Default)]
pub struct Drain {
    pub(crate) state: Arc<DrainState>,
    pub(crate) connection: Option<u64>,
}

impl Drain {
    pub fn new() -> Drain {
        Drain::default()
    }

    pub(crate) fn attributed_connection(&self) -> Option<u64> {
        self.connection.or_else(|| current_connection(&self.state))
    }
}
