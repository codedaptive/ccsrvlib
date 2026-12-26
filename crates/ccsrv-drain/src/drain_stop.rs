use std::collections::HashMap;
use std::mem::take;
use std::sync::{Arc, MutexGuard};
use std::time::Duration;

use ccsrv_ready::lock_ignoring_poison;

use crate::conn::Closer;
use crate::drain_state::DrainState;
use crate::ledger::Ledger;
use crate::{CloseReason, Drain, DrainEnd};

impl Drain {
    pub fn stop(&self, drain_limit: Duration, cancel_grace: Duration) -> DrainEnd {
        let mut ledger = lock_ignoring_poison(&self.state.ledger);
        ledger.draining = true;
        ledger.cancel_grace = Some(cancel_grace);
        let (idle, busy): (HashMap<_, _>, HashMap<_, _>) = take(&mut ledger.connections)
            .into_iter()
            .partition(|(_, conn)| conn.in_flight == 0);
        ledger.connections = busy;
        drop(ledger);
        for conn in idle.into_values() {
            (conn.close)(CloseReason::Idle);
        }

        let mut ledger = wait_for_requests(&self.state, drain_limit);
        if ledger.total == 0 {
            return DrainEnd::Drained;
        }
        ledger.cancelled = true;
        let late: Vec<Closer> = ledger
            .connections
            .values()
            .map(|conn| Arc::clone(&conn.close))
            .collect();
        drop(ledger);
        for close in late {
            close(CloseReason::Limit);
        }

        let mut ledger = wait_for_requests(&self.state, cancel_grace);
        if ledger.total == 0 {
            return DrainEnd::Cancelled;
        }
        let remaining = take(&mut ledger.connections);
        drop(ledger);
        for conn in remaining.into_values() {
            (conn.close)(CloseReason::Cut);
        }
        DrainEnd::Cut
    }
}

fn wait_for_requests(state: &DrainState, limit: Duration) -> MutexGuard<'_, Ledger> {
    state
        .changed
        .wait_timeout_while(lock_ignoring_poison(&state.ledger), limit, |ledger| {
            ledger.total > 0
        })
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .0
}
