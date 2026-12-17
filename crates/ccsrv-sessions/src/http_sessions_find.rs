//! `HttpSessions::find`.

use super::http_session_idle::HTTP_SESSION_IDLE;
use super::HttpSessions;
use ccsrv_ready::lock_ignoring_poison;
use std::sync::Arc;
use std::time::Instant;

impl<S> HttpSessions<S> {
    /// The live session `id` names, marked used at `now`; None when there is none, or when it has been idle
    /// for `HTTP_SESSION_IDLE` at `now`, in which case it is dropped.
    pub fn find(&self, id: &str, now: Instant) -> Option<Arc<S>> {
        let mut live = lock_ignoring_poison(&self.live);
        let entry = live.get_mut(id)?;
        if now.saturating_duration_since(entry.last_use) >= HTTP_SESSION_IDLE {
            live.remove(id);
            return None;
        }
        entry.last_use = now;
        Some(entry.session.clone())
    }
}
