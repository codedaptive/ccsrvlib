//! `Write` for `&LocalStream` on Windows, as std's `UnixStream` has.
//!
//! Uses `unsafe` twice, in the call that begins the write inside `overlapped_io`: `SetLastError`
//! to refuse a write once this side is shut for writing, and `WriteFile`, with `GetLastError` /
//! `SetLastError` to hand `overlapped_io` the thread's last error past the release of the
//! `pending_reads` lock.

use super::{os_error_is, overlapped_io, LocalStream};
use std::io::{self, Write};
use std::os::windows::io::AsRawHandle;
use std::ptr::null_mut;
use std::sync::atomic::Ordering;
use std::sync::PoisonError;
use windows_sys::Win32::Foundation::{GetLastError, SetLastError, ERROR_OPERATION_ABORTED};
use windows_sys::Win32::Storage::FileSystem::WriteFile;
use windows_sys::Win32::System::Threading::INFINITE;
use windows_sys::Win32::System::IO::OVERLAPPED;

impl Write for &LocalStream {
    /// Writes to the peer, waiting until the pipe takes the bytes. BrokenPipe once this side is
    /// shut for writing, and for a pending write `shutdown(Both)` cancelled (it fails with
    /// ERROR_OPERATION_ABORTED after `shut_write` is set); a peer that has gone (ERROR_NO_DATA,
    /// ERROR_BROKEN_PIPE) is BrokenPipe too, as std maps those codes. The write is begun under
    /// the `pending_reads` lock, which `shutdown(Both)` also holds while it sets `shut_write` and
    /// cancels every operation on the handle: either the write sees the flag and never begins,
    /// or it has begun before `shutdown` cancels and is cancelled.
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let shared = &*self.shared;
        if shared.shut_write.load(Ordering::SeqCst) {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let handle = shared.handle.as_raw_handle();
        let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
        let mut ov = OVERLAPPED::default();
        let written = overlapped_io(handle, INFINITE, &mut ov, |ov| {
            let pending = shared
                .pending_reads
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if shared.shut_write.load(Ordering::SeqCst) {
                drop(pending);
                // SAFETY: sets this thread's last error, which overlapped_io reads as the result.
                unsafe { SetLastError(ERROR_OPERATION_ABORTED) };
                return 0;
            }
            // SAFETY: buf is valid for len bytes and outlives the operation, which overlapped_io
            // waits out; ov is the caller's OVERLAPPED, alive until after the operation finishes.
            // The last error is kept across the lock's release, which overlapped_io reads after.
            unsafe {
                let started = WriteFile(handle, buf.as_ptr(), len, null_mut(), ov);
                let error = GetLastError();
                drop(pending);
                SetLastError(error);
                started
            }
        });
        match written {
            Ok(n) => Ok(n as usize),
            Err(error)
                if os_error_is(&error, ERROR_OPERATION_ABORTED)
                    && shared.shut_write.load(Ordering::SeqCst) =>
            {
                Err(io::ErrorKind::BrokenPipe.into())
            }
            Err(error) => Err(error),
        }
    }

    /// A pipe has no user-space buffer to flush.
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
