//! What every HTTP connection of one server shares.

use super::{HttpApp, HttpSessions};
use ccsrv_identity::ToolId;
use std::sync::Arc;

/// The HTTP transport's state: the tool's app, the live sessions by `Mcp-Session-Id`, and the server's pid,
/// sent on every response as `<Name>-Server-Pid` so a client can tell this server from another program on the
/// port.
pub struct HttpShared<A: HttpApp> {
    pub tool: ToolId,
    pub app: Arc<A>,
    pub sessions: HttpSessions<A::Session>,
    pub server_pid: u32,
}
