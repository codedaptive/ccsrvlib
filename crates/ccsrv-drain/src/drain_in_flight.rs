use ccsrv_ready::lock_ignoring_poison;

use crate::Drain;

impl Drain {
    pub fn in_flight(&self) -> usize {
        lock_ignoring_poison(&self.state.ledger).total
    }
}
