//! The live HTTP sessions.

use super::http_session_entry::HttpSessionEntry;
use std::collections::HashMap;
use std::sync::Mutex;

/// The live sessions by id. A session idle for `HTTP_SESSION_IDLE` is gone; at most `MAX_HTTP_SESSIONS` live
/// at once (opening one more drops the least recently used).
pub struct HttpSessions<S> {
    pub(super) live: Mutex<HashMap<String, HttpSessionEntry<S>>>,
}

impl<S> Default for HttpSessions<S> {
    fn default() -> Self {
        HttpSessions { live: Mutex::new(HashMap::new()) }
    }
}
