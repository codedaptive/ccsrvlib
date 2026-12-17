//! What one attempt to reach the machine server found.

use ccsrv_local::LocalStream;

/// The outcome of exchanging hellos with a server.
#[derive(Debug)]
pub enum ServerConnect {
    /// A server of this version answered; its hello is read and the client hello sent, so the stream is ready
    /// for JSON-RPC.
    Connected(LocalStream),
    /// A server of an older release answered (its version named here): the launcher's to replace.
    OlderVersion(String),
    /// A server of another version, not older, answered (named here). Definitive: the launcher answers
    /// its calls with an error saying why and never pipes through it.
    OtherVersion(String),
    /// Nothing answered with a hello: no socket, a refused connection, or no hello in time.
    Unreachable,
}
