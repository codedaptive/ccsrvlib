use super::{stop_server, tool_state_dir};
use ccsrv_daemon::{ServerPaths, ToolId};

pub fn run_stop(tool: &ToolId) -> Result<bool, String> {
    match ServerPaths::for_state_dir(tool, &tool_state_dir(tool)?) {
        Some(paths) => stop_server(tool, &paths, &|_| true),
        None => Ok(false),
    }
}
