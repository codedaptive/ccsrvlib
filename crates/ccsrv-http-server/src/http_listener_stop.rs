//! `HttpListener::stop`.

use super::HttpListener;
use ccsrv_ready::lock_ignoring_poison;
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpStream};
use std::sync::atomic::Ordering;
use std::time::Duration;

/// Bounds the wake connection; the accept loop's own poll timeout ends it even when the wake fails.
const WAKE_TIMEOUT: Duration = Duration::from_millis(200);

impl HttpListener {
    /// Ends the listener: sets `stopping`, wakes the accept loop's poll with one connection (a failed wake only
    /// delays it to the poll's timeout), joins the accept loop, so the port is closed, then shuts every
    /// connection being served; shutting them after the join leaves none accepted later unshut. Connection
    /// threads are not joined, as the socket's are not: one may be inside a long tool call, and its reply then
    /// fails on the shut stream. A second call finds nothing left to do.
    pub fn stop(&mut self) {
        self.stopping.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = TcpStream::connect_timeout(
                &SocketAddr::from((Ipv4Addr::LOCALHOST, self.port)),
                WAKE_TIMEOUT,
            );
            let _ = thread.join();
        }
        for (_, stream) in lock_ignoring_poison(&self.connections).drain() {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}
