//! `HttpSessions::end`.

use super::http_session_idle::HTTP_SESSION_IDLE;
use super::HttpSessions;
use ccsrv_ready::lock_ignoring_poison;
use std::time::Instant;

impl<S> HttpSessions<S> {
    /// Ends session `id` (a client's DELETE); false when no live session has that id at `now`, which includes
    /// one idle for `HTTP_SESSION_IDLE` at `now` (removed all the same), as `find` judges it. A request
    /// already being answered for it finishes, since it holds its own reference.
    pub fn end(&self, id: &str, now: Instant) -> bool {
        lock_ignoring_poison(&self.live)
            .remove(id)
            .is_some_and(|entry| now.saturating_duration_since(entry.last_use) < HTTP_SESSION_IDLE)
    }
}
