//! One live HTTP session.

use std::sync::Arc;
use std::time::Instant;

/// A session and when it was last used.
pub(super) struct HttpSessionEntry<S> {
    pub(super) session: Arc<S>,
    pub(super) last_use: Instant,
}
