//! The client side of a version handshake on an open connection.

use super::{is_older_release, read_server_hello, ServerConnect, ToolId};
use ccsrv_local::LocalStream;
use std::io::Write;
use std::time::Duration;

/// Reads the server hello before sending any client bytes. Only a server of this tool's exact
/// version gets the client hello. An older release can be replaced, any other mismatch cannot.
pub fn exchange_hello(
    tool: &ToolId,
    mut stream: LocalStream,
    version: &str,
    hello_timeout: Duration,
    hello_line: &str,
) -> ServerConnect {
    let Some(server) = read_server_hello(tool, &mut stream, hello_timeout) else {
        return ServerConnect::Unreachable;
    };
    if server.version != version && is_older_release(&server.version, version) {
        return ServerConnect::OlderVersion(server.version);
    }
    if server.version != version {
        return ServerConnect::OtherVersion(server.version);
    }
    // A failed write is harmless: the server serves the session without a hello (and so without an anchor),
    // and the close that follows such a failure ends the caller's exchange anyway.
    let _ = writeln!(stream, "{hello_line}");
    ServerConnect::Connected(stream)
}
