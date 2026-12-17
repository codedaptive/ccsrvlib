//! The server's install-change log line.

/// The fork's exit explanation, without the newline the log writer supplies.
pub fn install_changed_line(tool: &super::ToolId, reason: &str) -> String {
    format!("{} {reason}; exiting so the next session starts a server from the current install.", tool.log_prefix())
}
