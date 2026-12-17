//! `LocalStream` on Windows: one end of a named pipe connection.

use super::PipeShared;
use std::io::{self, Read, Write};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

/// One end of a named pipe connection, with the methods of std's `UnixStream` the server and its clients call.
/// Clones share one handle (`try_clone`).
#[derive(Debug)]
pub struct LocalStream {
    pub(crate) shared: Arc<PipeShared>,
}

impl Read for LocalStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (&*self).read(buf)
    }
}

impl Write for LocalStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        (&*self).write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        (&*self).flush()
    }
}

impl LocalStream {
    /// Another stream on the same pipe handle, as a socket clone shares its descriptor: a shutdown or a read
    /// timeout through either reaches both. Always Ok; the Result matches std's `UnixStream::try_clone`.
    pub fn try_clone(&self) -> io::Result<LocalStream> {
        Ok(LocalStream {
            shared: Arc::clone(&self.shared),
        })
    }

    /// Does nothing: a pipe stream is never nonblocking. The server calls it on unix only to clear the flag an
    /// accepted socket inherits from its listener on macOS, which an accepted pipe never has.
    pub fn set_nonblocking(&self, _nonblocking: bool) -> io::Result<()> {
        Ok(())
    }

    /// Bounds every later read of this stream and its clones by `timeout` (None: no bound), as SO_RCVTIMEO
    /// does; a read that runs out is WouldBlock. A zero timeout is InvalidInput, as std's. Below a millisecond
    /// rounds up to one.
    pub fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        let ms = match timeout {
            None => 0,
            Some(timeout) if timeout.is_zero() => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "cannot set a 0 duration timeout",
                ))
            }
            Some(timeout) => u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX).max(1),
        };
        self.shared.read_timeout_ms.store(ms, Ordering::SeqCst);
        Ok(())
    }
}
