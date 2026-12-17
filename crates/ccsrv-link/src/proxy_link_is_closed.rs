//! `ProxyLink::is_closed`.

use super::ProxyLink;

impl ProxyLink {
    /// Whether the client has gone (`close`): nothing is attached or retried after that.
    pub fn is_closed(&self) -> bool {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).closed
    }
}
