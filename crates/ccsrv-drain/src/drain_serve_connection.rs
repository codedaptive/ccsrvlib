use std::cell::Cell;
use std::sync::Arc;

use ccsrv_ready::lock_ignoring_poison;

use crate::conn::Conn;
use crate::drain_state::DrainState;
use crate::{CloseReason, Drain};

thread_local! {
    static CURRENT: Cell<Option<(usize, u64)>> = const { Cell::new(None) };
}

struct Serving<'a> {
    state: &'a DrainState,
    id: u64,
    previous: Option<(usize, u64)>,
}

impl Drop for Serving<'_> {
    fn drop(&mut self) {
        CURRENT.set(self.previous);
        let _unregistered = lock_ignoring_poison(&self.state.ledger)
            .connections
            .remove(&self.id);
    }
}

impl Drain {
    pub fn serve_connection<R>(
        &self,
        close: impl Fn(CloseReason) + Send + Sync + 'static,
        serve: impl FnOnce() -> R,
    ) -> R {
        let id = register(
            &self.state,
            Conn {
                in_flight: 0,
                close: Arc::new(close),
            },
        );
        let _serving = Serving {
            state: &self.state,
            id,
            previous: CURRENT.replace(Some((address(&self.state), id))),
        };
        serve()
    }
}

pub(crate) fn current_connection(state: &DrainState) -> Option<u64> {
    CURRENT
        .get()
        .filter(|(owner, _)| *owner == address(state))
        .map(|(_, id)| id)
}

fn register(state: &DrainState, conn: Conn) -> u64 {
    let mut ledger = lock_ignoring_poison(&state.ledger);
    let id = ledger.next_id;
    ledger.next_id += 1;
    ledger.connections.insert(id, conn);
    id
}

fn address(state: &DrainState) -> usize {
    state as *const DrainState as usize
}
