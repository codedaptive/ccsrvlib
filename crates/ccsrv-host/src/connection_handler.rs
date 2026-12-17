//! What a tool gives the server so it can serve the tool's connections.

use ccsrv_local::LocalStream;
use std::io::BufRead;

/// The pids a client hello names: the launcher's own and, when it sent one, its host's. The server's dead-client
/// sweep closes a connection once either has exited.
pub trait ClientPids {
    fn pid(&self) -> u32;
    fn host_pid(&self) -> Option<u32>;
}

/// A tool's side of every local connection. The server writes its hello, waits briefly for the client hello and
/// hands the rest of the connection to `serve`. Everything a session does is the tool's.
pub trait ConnectionHandler: Send + Sync + 'static {
    /// What the tool keeps from one client hello.
    type Peers: ClientPids + Clone + Send + Sync + 'static;

    /// The peers in `line` when it is this tool's client hello, or None, in which case the line is the
    /// client's first message and is handed to `serve` as input.
    fn parse_hello(&self, line: &str) -> Option<Self::Peers>;

    /// Serves one connection until it ends. `heard` is true when the client sent its hello or a first line
    /// within the hello wait. `input` yields everything the client sends after its hello; `output` writes to
    /// it. The connection is shut down when this returns; a handler that joins a reader thread of its own must
    /// shut `output` down first.
    fn serve(
        &self,
        peers: Option<&Self::Peers>,
        heard: bool,
        input: Box<dyn BufRead + Send>,
        output: LocalStream,
    ) -> std::io::Result<()>;
}
