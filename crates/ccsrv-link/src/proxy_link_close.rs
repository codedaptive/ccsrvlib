//! `ProxyLink::close`: the client has gone.

use super::{LinkStatus, ProxyLink};
use std::net::Shutdown;

impl ProxyLink {
    /// Ends the proxy's side: closing the server connection is what tells the server to drop this client's
    /// session. The link is marked failed and closed first, so the reader that sees the close re-serves
    /// nothing and no server is attached or retried after it. Then waits for the offline worker to answer the
    /// lines already queued, so no reply is lost when the process exits.
    pub fn close(&self) {
        let status = {
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            state.closed = true;
            self.changed.notify_all();
            // A disconnected sender in its place ends the worker once the queue is empty.
            state.offline = std::sync::mpsc::channel().0;
            std::mem::replace(&mut state.status, LinkStatus::Failed)
        };
        if let LinkStatus::Ready(stream, _) = status {
            let _ = stream.shutdown(Shutdown::Both);
        }
        let worker = self
            .offline_worker
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        if let Some(worker) = worker {
            let _ = worker.join();
        }
    }
}
