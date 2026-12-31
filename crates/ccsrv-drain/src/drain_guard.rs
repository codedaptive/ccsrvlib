use std::sync::Arc;

use ccsrv_ready::lock_ignoring_poison;

use crate::conn::Closer;
use crate::drain_state::DrainState;
use crate::ledger::Ledger;
use crate::CloseReason;

pub struct DrainGuard {
    pub(crate) state: Arc<DrainState>,
    pub(crate) connection: Option<u64>,
}

impl DrainGuard {
    pub fn is_cancelled(&self) -> bool {
        lock_ignoring_poison(&self.state.ledger).cancelled
    }
}

impl Drop for DrainGuard {
    fn drop(&mut self) {
        let mut ledger = lock_ignoring_poison(&self.state.ledger);
        ledger.total -= 1;
        let idle = self.connection.and_then(|id| end_request(&mut ledger, id));
        drop(ledger);
        if let Some(close) = idle {
            close(CloseReason::Idle);
        }
        self.state.changed.notify_all();
    }
}

fn end_request(ledger: &mut Ledger, id: u64) -> Option<Closer> {
    let conn = ledger.connections.get_mut(&id)?;
    conn.in_flight -= 1;
    if conn.in_flight > 0 || !ledger.draining {
        return None;
    }
    ledger.connections.remove(&id).map(|conn| conn.close)
}
