//! A session that answers JSON-RPC lines.

/// One MCP session: answers one JSON-RPC message (a line, without its newline) with its reply, or None for a
/// notification. The tool's session type implements it; the HTTP transport (`HttpShared`) and the relay
/// (`ccsrv_relay`) only pass lines through it.
pub trait LineHandler: Send + Sync {
    fn handle_line(&self, line: &str) -> Option<String>;
}
