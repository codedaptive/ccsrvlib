use ccsrv_ready::lock_ignoring_poison;

use crate::Drain;

impl Drain {
    pub fn is_draining(&self) -> bool {
        lock_ignoring_poison(&self.state.ledger).draining
    }
}
