//! `overlapped_io`: one overlapped read or write, waited for with a bound.
//!
//! Uses `unsafe` three times: waiting on the event, cancelling the operation, and collecting its result. The
//! caller's `start` makes the call that begins the operation.

use super::{new_event, os_error_is};
use std::io;
use std::os::windows::io::AsRawHandle;
use windows_sys::Win32::Foundation::{
    ERROR_IO_PENDING, ERROR_OPERATION_ABORTED, HANDLE, TRUE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::System::Threading::WaitForSingleObject;
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};

/// Runs the operation `start` begins on `handle` with `overlapped`, the caller's fresh OVERLAPPED
/// (its event is set here), and waits up to `timeout_ms` (`INFINITE` for no bound) for it. The
/// caller owns `overlapped`, so it can name the operation to another thread (a shutdown cancelling
/// a read) for as long as it holds the struct. Returns the bytes it transferred. When the wait
/// times out, the operation is cancelled and then waited for to the end, so it is finished when
/// this returns and the kernel never writes to `overlapped` after: if it completed before the
/// cancel took hold, its bytes are returned; otherwise the error is WouldBlock, what a Unix
/// socket's read returns when SO_RCVTIMEO runs out. When `start` returns 0, the thread's last
/// error is the result unless it is ERROR_IO_PENDING. Other failures are the OS error.
pub(super) fn overlapped_io(
    handle: HANDLE,
    timeout_ms: u32,
    overlapped: &mut OVERLAPPED,
    start: impl FnOnce(*mut OVERLAPPED) -> i32,
) -> io::Result<u32> {
    let event = new_event()?;
    overlapped.hEvent = event.as_raw_handle();
    if start(overlapped) == 0 {
        let error = io::Error::last_os_error();
        if !os_error_is(&error, ERROR_IO_PENDING) {
            return Err(error);
        }
    }
    // SAFETY: event is a live event handle owned for this whole call.
    let waited = unsafe { WaitForSingleObject(event.as_raw_handle(), timeout_ms) };
    if waited != WAIT_OBJECT_0 {
        // SAFETY: handle is live and overlapped is the operation begun on it; cancelling a
        // finished one is a no-op.
        unsafe { CancelIoEx(handle, overlapped) };
    }
    let mut transferred = 0u32;
    // SAFETY: waiting (TRUE) returns only once the operation has finished, so overlapped is no longer in use.
    if unsafe { GetOverlappedResult(handle, overlapped, &mut transferred, TRUE) } != 0 {
        return Ok(transferred);
    }
    let error = io::Error::last_os_error();
    if waited == WAIT_TIMEOUT && os_error_is(&error, ERROR_OPERATION_ABORTED) {
        return Err(io::ErrorKind::WouldBlock.into());
    }
    Err(error)
}
