use super::{Drain, HttpApp, HttpSessions};
use ccsrv_identity::ToolId;
use std::sync::Arc;

pub struct HttpShared<A: HttpApp> {
    pub tool: ToolId,
    pub app: Arc<A>,
    pub sessions: HttpSessions<A::Session>,
    pub server_pid: u32,
    pub drain: Drain,
}
