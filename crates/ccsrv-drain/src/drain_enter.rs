use std::sync::Arc;

use ccsrv_ready::lock_ignoring_poison;

use crate::{Drain, DrainGuard};

impl Drain {
    pub fn enter(&self) -> Option<DrainGuard> {
        let mut ledger = lock_ignoring_poison(&self.state.ledger);
        if ledger.draining {
            return None;
        }
        ledger.total += 1;
        let connection = self.attributed_connection();
        if let Some(conn) = connection.and_then(|id| ledger.connections.get_mut(&id)) {
            conn.in_flight += 1;
        }
        Some(DrainGuard {
            state: Arc::clone(&self.state),
            connection,
        })
    }
}
