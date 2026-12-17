//! `LocalStream::connect` on Windows.
//!
//! Uses `unsafe` three times: `CreateFileW`, taking ownership of the handle it returns, and `WaitNamedPipeW`.

use super::{os_error_is, wide_name, LocalStream, PipeShared};
use std::io;
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::Arc;
use windows_sys::Win32::Foundation::{
    ERROR_PIPE_BUSY, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_FLAG_OVERLAPPED, OPEN_EXISTING};
use windows_sys::Win32::System::Pipes::WaitNamedPipeW;

/// How long a client waits for a free instance when every instance of the pipe is busy (a client connected to
/// it and the server has not yet made the next one).
const PIPE_BUSY_WAIT_MS: u32 = 1000;

impl LocalStream {
    /// Connects to the named pipe `path` as a client. When every instance is busy, waits up to
    /// `PIPE_BUSY_WAIT_MS` for one and tries once more. A pipe no server holds is NotFound, as a Unix socket
    /// path with no listener is.
    pub fn connect(path: impl AsRef<Path>) -> io::Result<LocalStream> {
        let path = path.as_ref();
        let name = wide_name(path);
        let handle = match open_client(&name) {
            Err(error) if os_error_is(&error, ERROR_PIPE_BUSY) => {
                // SAFETY: name is NUL-terminated UTF-16 that outlives the call.
                unsafe { WaitNamedPipeW(name.as_ptr(), PIPE_BUSY_WAIT_MS) };
                open_client(&name)?
            }
            opened => opened?,
        };
        Ok(LocalStream {
            shared: Arc::new(PipeShared::new(handle, false, Some(path.to_path_buf()))),
        })
    }
}

/// Opens the client end of pipe `name` for overlapped reads and writes, shared with no other opener.
fn open_client(name: &[u16]) -> io::Result<OwnedHandle> {
    // SAFETY: name is NUL-terminated UTF-16 that outlives the call; null security attributes and template are
    // allowed.
    let handle = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            null(),
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED,
            null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: handle is a fresh, valid handle nothing else owns.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}
