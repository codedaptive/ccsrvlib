//! `ProxyLink::write_line`.

use super::ProxyLink;
use std::io::Write;

impl ProxyLink {
    /// Writes `line` and a newline to the client and flushes it at once (the client waits for it). A client
    /// that has gone has nobody to tell; its closed stdin ends the proxy.
    pub(super) fn write_line(&self, line: &str) {
        let mut out = self.out.lock().unwrap_or_else(|e| e.into_inner());
        let _ = out
            .write_all(line.as_bytes())
            .and_then(|_| out.write_all(b"\n"))
            .and_then(|_| out.flush());
    }
}
