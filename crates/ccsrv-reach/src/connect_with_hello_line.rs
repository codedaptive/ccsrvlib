//! One attempt to reach the machine server at one socket, with a hello already serialized.

use ccsrv_hello::{exchange_hello, ServerConnect};
use ccsrv_identity::ToolId;
use ccsrv_local::LocalStream;
use std::path::Path;
use std::time::Duration;

/// Connects to `socket`, checks the server's hello names exactly `version`, and sends `hello_line` (one JSON
/// object, written as one line) before anything else. An older release is `OlderVersion`, any other version
/// `OtherVersion`; neither is sent the hello. A hello without the tool's key (a 0.1 server's says `codegraph`) is not
/// one: that server is `Unreachable`, never `OlderVersion` (spec rule 0). `hello_timeout` bounds the wait for the
/// server's hello. Prints nothing: the caller says what an outcome means for its user.
pub fn connect_with_hello_line(
    tool: &ToolId,
    socket: &Path,
    version: &str,
    hello_timeout: Duration,
    hello_line: &str,
) -> ServerConnect {
    let Ok(stream) = LocalStream::connect(socket) else {
        return ServerConnect::Unreachable;
    };
    exchange_hello(tool, stream, version, hello_timeout, hello_line)
}
