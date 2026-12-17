//! `LocalStream::shutdown` on Windows.
//!
//! Uses `unsafe` three times: `CancelIoEx` on each registered read, for Read; `CancelIoEx` on the
//! whole handle, for Both; and `DisconnectNamedPipe`, for Both on the server's end.

use super::LocalStream;
use std::io;
use std::net::Shutdown;
use std::os::windows::io::AsRawHandle;
use std::ptr::{null, without_provenance};
use std::sync::atomic::Ordering;
use std::sync::PoisonError;
use windows_sys::Win32::System::Pipes::DisconnectNamedPipe;
use windows_sys::Win32::System::IO::CancelIoEx;

impl LocalStream {
    /// Shuts this end of the connection, for every clone. Read: later reads are end of stream,
    /// and each read pending in another thread is cancelled so it returns end of stream at once;
    /// only those reads are cancelled, so a pending write carries on. Write: later writes are
    /// BrokenPipe and nothing pending is cancelled, so a pending write carries on to its end; a
    /// pipe has no half-close, so the peer sees end of stream only when the last handle of this
    /// end closes. Both: both, and every operation pending on the handle is cancelled, reads and
    /// writes alike, so a pending read returns end of stream and a pending write BrokenPipe at
    /// once; the server's end also disconnects the pipe, so the client reads end of stream at
    /// once; bytes the client has not read yet are discarded. Read and Both set their flags and
    /// cancel under the `pending_reads` lock, which a read or write holds while it checks its
    /// flag and begins, so no operation begins unseen between the two. Always Ok: the handle is
    /// valid for the stream's whole life, and cancelling an operation already finished or
    /// disconnecting a connection already gone changes nothing.
    pub fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        let shared = &*self.shared;
        let handle = shared.handle.as_raw_handle();
        match how {
            Shutdown::Read => {
                let pending = shared
                    .pending_reads
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                shared.shut_read.store(true, Ordering::SeqCst);
                for &addr in pending.iter() {
                    // SAFETY: handle is live, and addr is the OVERLAPPED of a read begun on it,
                    // which its reader keeps alive until the read has finished and unregisters
                    // only under this lock; cancelling a read already finished is a no-op.
                    unsafe { CancelIoEx(handle, without_provenance(addr)) };
                }
            }
            Shutdown::Write => shared.shut_write.store(true, Ordering::SeqCst),
            Shutdown::Both => {
                let _pending = shared
                    .pending_reads
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                shared.shut_read.store(true, Ordering::SeqCst);
                shared.shut_write.store(true, Ordering::SeqCst);
                // SAFETY: handle is live; a null OVERLAPPED cancels every read and write this
                // process has pending on it, and touches no OVERLAPPED's memory. Held under the
                // lock, so every read or write that begins has begun by now or sees its flag.
                unsafe { CancelIoEx(handle, null()) };
                if shared.server_end {
                    // SAFETY: handle is the live server end of a named pipe instance.
                    unsafe { DisconnectNamedPipe(handle) };
                }
            }
        }
        Ok(())
    }
}
