use std::sync::Arc;

use crate::drain_state::DrainState;

#[derive(Clone, Default)]
pub struct Drain {
    pub(crate) state: Arc<DrainState>,
}

impl Drain {
    pub fn new() -> Drain {
        Drain::default()
    }
}
