//! `HttpSessions::open`.

use super::http_session_entry::HttpSessionEntry;
use super::http_session_idle::HTTP_SESSION_IDLE;
use super::max_http_sessions::MAX_HTTP_SESSIONS;
use super::{new_session_id, HttpSessions};
use ccsrv_ready::lock_ignoring_poison;
use std::io;
use std::sync::Arc;
use std::time::Instant;

impl<S> HttpSessions<S> {
    /// Makes `session` live under a new id, used at `now`, and returns the id. Sessions idle for
    /// `HTTP_SESSION_IDLE` at `now` are dropped first; then, with `MAX_HTTP_SESSIONS` still live, the least
    /// recently used is. Fails only when no id can be made.
    pub fn open(&self, session: S, now: Instant) -> io::Result<String> {
        let id = new_session_id()?;
        let mut live = lock_ignoring_poison(&self.live);
        live.retain(|_, entry| now.saturating_duration_since(entry.last_use) < HTTP_SESSION_IDLE);
        if live.len() >= MAX_HTTP_SESSIONS {
            let oldest = live.iter().min_by_key(|(_, entry)| entry.last_use).map(|(key, _)| key.clone());
            if let Some(oldest) = oldest {
                live.remove(&oldest);
            }
        }
        live.insert(id.clone(), HttpSessionEntry { session: Arc::new(session), last_use: now });
        Ok(id)
    }
}
