use std::sync::Arc;

use crate::CloseReason;

pub(crate) type Closer = Arc<dyn Fn(CloseReason) + Send + Sync>;

pub(crate) struct Conn {
    pub(crate) in_flight: usize,
    pub(crate) close: Closer,
}
