//! `PipeShared`: the state every clone of one pipe stream shares.

use std::os::windows::io::OwnedHandle;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::Mutex;

/// One open pipe end and what its streams have done to it. Shared, like a socket's descriptor and
/// its SO_RCVTIMEO, so a shutdown or a read timeout set through one clone holds for all of them.
#[derive(Debug)]
pub(crate) struct PipeShared {
    pub(super) handle: OwnedHandle,
    /// The server's end of a connection, which `shutdown(Both)` disconnects.
    pub(super) server_end: bool,
    /// The pipe the client end connected to; None for the server's end.
    pub(crate) name: Option<PathBuf>,
    /// Reads return end of stream once set. Stored under `pending_reads`' lock, so a read either
    /// sees it before it begins or is registered for `shutdown` to cancel.
    pub(super) shut_read: AtomicBool,
    /// The addresses of the OVERLAPPEDs of the reads now begun on this handle, so
    /// `shutdown(Read)` cancels those reads and nothing else. Addresses, not pointers, because
    /// raw pointers are neither Send nor Sync. Its lock is also held by each write while it
    /// checks `shut_write` and begins, and by `shutdown(Both)` while it sets both flags and
    /// cancels every operation on the handle.
    pub(super) pending_reads: Mutex<Vec<usize>>,
    /// Writes fail with BrokenPipe once set. `shutdown(Both)` stores it under `pending_reads`'
    /// lock, so a write either sees it before it begins or has begun and is cancelled.
    pub(super) shut_write: AtomicBool,
    /// The read timeout in milliseconds; 0 is none.
    pub(super) read_timeout_ms: AtomicU64,
}

impl PipeShared {
    /// A fresh, open pipe end with no timeout.
    pub(super) fn new(handle: OwnedHandle, server_end: bool, name: Option<PathBuf>) -> PipeShared {
        PipeShared {
            handle,
            server_end,
            name,
            shut_read: AtomicBool::new(false),
            pending_reads: Mutex::new(Vec::new()),
            shut_write: AtomicBool::new(false),
            read_timeout_ms: AtomicU64::new(0),
        }
    }
}
