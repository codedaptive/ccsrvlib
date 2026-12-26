use ccsrv_daemon::{Drain, ToolId};
use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

#[derive(Clone)]
pub struct Session {
    pub tool: ToolId,
    pub pid: u32,
    pub version: &'static str,
    pub state_dir: PathBuf,
    pub database: PathBuf,
    pub starts: i64,
    pub drain: Drain,
    pub waiting: Arc<AtomicUsize>,
}
