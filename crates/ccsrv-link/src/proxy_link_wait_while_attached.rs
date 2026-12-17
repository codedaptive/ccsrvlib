//! `ProxyLink::wait_while_attached`.

use super::{LinkStatus, ProxyLink};

impl ProxyLink {
    /// Blocks while the link is attached to a server and the client is still there; returns at once
    /// otherwise. The retry loop (`keep_link`) waits here for the connection to end.
    pub fn wait_while_attached(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        while matches!(state.status, LinkStatus::Ready(..)) && !state.closed {
            state = self.changed.wait(state).unwrap_or_else(|e| e.into_inner());
        }
    }
}
