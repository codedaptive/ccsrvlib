//! `ProxyLink::heartbeat`.

use super::ProxyLink;

impl ProxyLink {
    /// Takes and releases the link's lock, which every client line and server reply passes through: the
    /// liveness watchdog's heartbeat for a proxy. It blocks while the link is wedged.
    pub fn heartbeat(&self) {
        drop(self.state.lock().unwrap_or_else(|e| e.into_inner()));
    }
}
