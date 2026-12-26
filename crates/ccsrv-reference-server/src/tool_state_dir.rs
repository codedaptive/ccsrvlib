use ccsrv_daemon::{state_dir, ToolId};
use std::path::{Path, PathBuf};

pub fn tool_state_dir(tool: &ToolId) -> Result<PathBuf, String> {
    state_dir(
        tool,
        std::env::var(tool.env("STATE_DIR")).ok().as_deref(),
        std::env::var("XDG_STATE_HOME").ok().as_deref(),
        std::env::var_os("HOME").as_deref().map(Path::new),
    )
}
