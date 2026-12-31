use std::sync::Arc;

use crate::Drain;

impl Drain {
    pub fn on_this_connection(&self) -> Drain {
        Drain {
            state: Arc::clone(&self.state),
            connection: self.attributed_connection(),
        }
    }
}
