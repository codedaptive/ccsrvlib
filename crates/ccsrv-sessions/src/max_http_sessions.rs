//! `MAX_HTTP_SESSIONS`.

/// The most sessions live at once: 1024. Opening one more drops the least recently used, so clients that
/// never DELETE cannot grow the table without bound within the idle time.
pub(super) const MAX_HTTP_SESSIONS: usize = 1024;
