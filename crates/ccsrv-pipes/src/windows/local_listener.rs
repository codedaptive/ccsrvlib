//! `LocalListener` on Windows: the server's named pipe.

use super::PendingConnect;
use ccsrv_ready::{lock_ignoring_poison, ListenerReadiness};
use std::io;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::PoisonError;
use windows_sys::Win32::System::Threading::INFINITE;

/// The server end of a named pipe, with the methods of std's `UnixListener` the server calls. It keeps one
/// instance waiting for a client at a time; accepting a client hands that instance to the stream and puts a
/// new one in its place.
pub struct LocalListener {
    pub(super) name: PathBuf,
    pub(super) pending: Mutex<PendingConnect>,
}

impl Drop for LocalListener {
    /// Cancels the waiting instance's pending connect and waits for the kernel to let go of its OVERLAPPED
    /// before the instance and the OVERLAPPED are freed.
    fn drop(&mut self) {
        self.pending
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .cancel();
    }
}

impl LocalListener {
    /// Does nothing: `accept` never blocks on a pipe listener. The server calls it on unix to make its socket
    /// listener's accept nonblocking.
    pub fn set_nonblocking(&self, _nonblocking: bool) -> io::Result<()> {
        Ok(())
    }
}

impl ListenerReadiness for LocalListener {
    /// Whether a client has connected to the waiting instance within `timeout_ms` (negative: no bound, as
    /// `poll`'s).
    fn readable_within(&self, timeout_ms: i32) -> io::Result<bool> {
        lock_ignoring_poison(&self.pending).connected_within(u32::try_from(timeout_ms).unwrap_or(INFINITE))
    }
}
