//! `LocalListener::accept` on Windows.

use super::{create_pipe_instance, LocalListener, LocalStream, PendingConnect, PipeShared};
use ccsrv_ready::lock_ignoring_poison;
use std::io;
use std::sync::Arc;

impl LocalListener {
    /// The connected client's stream, the server's end (it has no name). It never blocks: with no client
    /// connected yet it is WouldBlock, as a nonblocking socket listener's accept; wait with `listener_ready`
    /// first. The next instance is made before the connected one is handed over, so a failure to make it
    /// leaves the client waiting to be accepted. The `()` stands where `UnixListener::accept` gives the peer's
    /// address, which a pipe client does not have.
    pub fn accept(&self) -> io::Result<(LocalStream, ())> {
        let mut pending = lock_ignoring_poison(&self.pending);
        if !pending.connected_within(0)? {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        let next = PendingConnect::new(create_pipe_instance(&self.name, false)?)?;
        let connected = std::mem::replace(&mut *pending, next);
        let stream = LocalStream {
            shared: Arc::new(PipeShared::new(connected.pipe, true, None)),
        };
        Ok((stream, ()))
    }
}
