//! The proxy between one MCP client and the machine server.

use super::LinkState;
use ccsrv_identity::ToolId;
use ccsrv_sessions::LineHandler;
use std::io::Write;
use std::sync::{Condvar, Mutex};
use std::thread::JoinHandle;

/// One client's proxy (spec item 2, the fork's local-handshake proxy): it answers the handshake and the
/// listings itself from `local`, forwards everything else to the machine server and writes the server's
/// replies back. While no server can be reached it opens no index and runs no tool: each request gets an
/// error saying why (`serve_offline`). Driven by `run_proxy`.
pub struct ProxyLink {
    pub(super) state: Mutex<LinkState>,
    /// Signalled whenever the link leaves `Ready` or the client goes, for `wait_while_attached`.
    pub(super) changed: Condvar,
    /// The client's stdout. Replies come from the client loop, the server reader and the offline worker, one
    /// whole line at a time under this lock.
    pub(super) out: Mutex<Box<dyn Write + Send>>,
    /// The session that answers `initialize` and the listings; it serves no tool call.
    pub(super) tool: ToolId,
    pub(super) local: Box<dyn LineHandler>,
    /// The thread that answers queued lines without a server (`serve_offline`), one at a time in queue order;
    /// `close` waits for it to finish what was queued.
    pub(super) offline_worker: Mutex<Option<JoinHandle<()>>>,
}
