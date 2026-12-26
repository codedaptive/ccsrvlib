use std::sync::{Condvar, Mutex};

use crate::ledger::Ledger;

#[derive(Default)]
pub(crate) struct DrainState {
    pub(crate) ledger: Mutex<Ledger>,
    pub(crate) changed: Condvar,
}
