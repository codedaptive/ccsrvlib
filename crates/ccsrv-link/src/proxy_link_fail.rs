//! `ProxyLink::fail`: no server, from now on.

use super::{LinkStatus, ProxyLink};

impl ProxyLink {
    /// Marks the link failed with `why`, says so on stderr once, and queues for the offline worker every
    /// client line that was waiting for the server or sent to it and not answered, so the client gets the
    /// error for each. They are queued under the lock, before any line routed after the failure, so the
    /// replies keep the client's order (the proxy's own local answers, such as the listings, are not queued).
    /// Called when no server could be reached, and when an attached server's connection ends. A link already
    /// failed only takes the new `why` for the errors that follow; a closed link does nothing more.
    pub fn fail(&self, why: &str) {
        {
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if state.closed {
                return;
            }
            state.why = why.to_string();
            if matches!(state.status, LinkStatus::Failed) {
                return;
            }
            state.status = LinkStatus::Failed;
            self.changed.notify_all();
            let mut lines = std::mem::take(&mut state.pending);
            lines.extend(
                std::mem::take(&mut state.inflight)
                    .into_iter()
                    .map(|(_, l)| l),
            );
            for line in lines {
                let _ = state.offline.send(line);
            }
        }
        eprintln!("[{} MCP] {why} Calls get this error until a server serves the session.", self.tool.label);
    }
}
