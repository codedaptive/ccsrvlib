//! The local endpoint and stream types for this platform.

mod wait_for_peer_read;
#[cfg(test)]
mod wait_for_peer_read_tests;

pub use wait_for_peer_read::wait_for_peer_read;

#[cfg(windows)]
pub use ccsrv_pipes::{local_endpoint, LocalListener, LocalStream};

/// The listener of the server's local connection: a Unix socket listener on unix, a named pipe server on
/// Windows (fork src/mcp/daemon-paths.ts:108-114).
#[cfg(unix)]
pub type LocalListener = std::os::unix::net::UnixListener;

/// The server's local connection: a Unix socket on unix, a named pipe on Windows (fork
/// src/mcp/daemon-paths.ts:108-114).
#[cfg(unix)]
pub type LocalStream = std::os::unix::net::UnixStream;

/// The path of the socket `stream` is connected to: None for the server's end, whose peer has no path.
#[cfg(unix)]
pub fn local_endpoint(stream: &LocalStream) -> Option<String> {
    stream
        .peer_addr()
        .ok()
        .and_then(|addr| addr.as_pathname().map(|p| p.display().to_string()))
}
