use std::sync::Arc;

use ccsrv_ready::lock_ignoring_poison;

use crate::drain_serve_connection::current_connection;
use crate::{Drain, DrainGuard};

impl Drain {
    pub fn enter(&self) -> Option<DrainGuard> {
        let mut ledger = lock_ignoring_poison(&self.state.ledger);
        if ledger.draining {
            return None;
        }
        ledger.total += 1;
        let connection = current_connection(&self.state);
        if let Some(conn) = connection.and_then(|id| ledger.connections.get_mut(&id)) {
            conn.in_flight += 1;
        }
        Some(DrainGuard {
            state: Arc::clone(&self.state),
            connection,
        })
    }
}
