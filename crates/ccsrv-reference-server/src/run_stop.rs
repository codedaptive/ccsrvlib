use super::{tool_state_dir, ClientHello, STOP_WAIT};
use ccsrv_daemon::{ServerPaths, ToolId};
use std::time::Instant;

pub fn run_stop(tool: &ToolId) -> Result<bool, String> {
    let Some(paths) = ServerPaths::for_state_dir(tool, &tool_state_dir(tool)?) else {
        return Ok(false);
    };
    ccsrv_relay::stop_server(
        tool,
        &paths,
        &ClientHello { pid: std::process::id(), host_pid: None }.to_line(tool),
        &|_| true,
        Instant::now() + STOP_WAIT,
    )
    .map_err(|e| e.to_string())
}
