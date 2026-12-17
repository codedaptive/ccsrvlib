//! `Read` for `&LocalStream` on Windows, as std's `UnixStream` has.
//!
//! Uses `unsafe` in the call that begins the read inside `overlapped_io`: `ReadFile`, and
//! `GetLastError` / `SetLastError` to hand `overlapped_io` the thread's last error past the
//! release of the `pending_reads` lock.

use super::{os_error_is, overlapped_io, LocalStream};
use std::io::{self, Read};
use std::os::windows::io::AsRawHandle;
use std::ptr::{addr_of, null_mut};
use std::sync::atomic::Ordering;
use std::sync::PoisonError;
use windows_sys::Win32::Foundation::{
    GetLastError, SetLastError, ERROR_BROKEN_PIPE, ERROR_OPERATION_ABORTED,
    ERROR_PIPE_NOT_CONNECTED,
};
use windows_sys::Win32::Storage::FileSystem::ReadFile;
use windows_sys::Win32::System::Threading::INFINITE;
use windows_sys::Win32::System::IO::OVERLAPPED;

impl Read for &LocalStream {
    /// Reads what the peer wrote, waiting at most the read timeout (`set_read_timeout`; WouldBlock
    /// when it runs out). End of stream (Ok(0)) once this side is shut for reading, once the peer
    /// has closed its end or the server has disconnected the pipe, and for any read that fails
    /// while this side is shut for reading (a read `shutdown` cancelled, or a timeout racing it).
    /// The read is begun under the `pending_reads` lock, which `shutdown` also holds while it
    /// sets `shut_read` and cancels the registered reads: either the read sees the flag and never
    /// begins, or it is registered before `shutdown` looks and is cancelled. Its OVERLAPPED lives
    /// in this frame and is unregistered only after the operation has finished, so a cancel
    /// always names a live one.
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let shared = &*self.shared;
        if shared.shut_read.load(Ordering::SeqCst) {
            return Ok(0);
        }
        let timeout = match shared.read_timeout_ms.load(Ordering::SeqCst) {
            0 => INFINITE,
            ms => u32::try_from(ms).map_or(INFINITE - 1, |ms| ms.min(INFINITE - 1)),
        };
        let handle = shared.handle.as_raw_handle();
        let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
        let mut ov = OVERLAPPED::default();
        let read = overlapped_io(handle, timeout, &mut ov, |ov| {
            let mut pending = shared
                .pending_reads
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if shared.shut_read.load(Ordering::SeqCst) {
                drop(pending);
                // SAFETY: sets this thread's last error, which overlapped_io reads as the result.
                unsafe { SetLastError(ERROR_OPERATION_ABORTED) };
                return 0;
            }
            pending.push(ov.addr());
            // SAFETY: buf is valid for len bytes and outlives the operation, which overlapped_io
            // waits out; ov is the caller's OVERLAPPED, alive until after the operation finishes.
            // The last error is kept across the lock's release, which overlapped_io reads after.
            unsafe {
                let started = ReadFile(handle, buf.as_mut_ptr(), len, null_mut(), ov);
                let error = GetLastError();
                drop(pending);
                SetLastError(error);
                started
            }
        });
        let addr = addr_of!(ov).addr();
        shared
            .pending_reads
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|&pending| pending != addr);
        match read {
            Ok(n) => Ok(n as usize),
            Err(_) if shared.shut_read.load(Ordering::SeqCst) => Ok(0),
            Err(error)
                if os_error_is(&error, ERROR_BROKEN_PIPE)
                    || os_error_is(&error, ERROR_PIPE_NOT_CONNECTED) =>
            {
                Ok(0)
            }
            Err(error) => Err(error),
        }
    }
}
