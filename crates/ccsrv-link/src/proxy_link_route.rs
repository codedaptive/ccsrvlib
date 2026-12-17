//! `ProxyLink::route`: one client line toward the server.

use super::{link_send, LinkStatus, ProxyLink};

impl ProxyLink {
    /// Sends `line` to the server when attached (`link_send`), keeps it for later while still connecting, and
    /// queues it for the offline worker when there is no server (in arrival order, under the lock).
    pub(super) fn route(&self, line: String) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        match &state.status {
            LinkStatus::Connecting => state.pending.push(line),
            LinkStatus::Failed => {
                let _ = state.offline.send(line);
            }
            LinkStatus::Ready(..) => link_send(&mut state, line),
        }
    }
}
