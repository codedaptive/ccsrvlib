//! One connection the server is serving.

use ccsrv_local::LocalStream;

/// A served connection: a handle to its stream (so stop and the dead-client sweep can shut it) and its client
/// hello once read.
pub struct ClientEntry<P> {
    pub stream: LocalStream,
    pub peers: Option<P>,
}
