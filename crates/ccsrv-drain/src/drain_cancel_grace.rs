use std::time::Duration;

use ccsrv_ready::lock_ignoring_poison;

use crate::Drain;

impl Drain {
    pub fn cancel_grace(&self) -> Duration {
        lock_ignoring_poison(&self.state.ledger).cancel_grace
    }
}
