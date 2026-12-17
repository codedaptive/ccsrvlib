//! `LocalListener::bind` on Windows.

use super::{create_pipe_instance, os_error_is, LocalListener, PendingConnect};
use std::io;
use std::path::Path;
use std::sync::Mutex;
use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_PIPE_BUSY};

impl LocalListener {
    /// Serves the named pipe `path`, as its first instance. A name another server holds already (the first
    /// instance then fails with access denied or busy) is AddrInUse, as a Unix socket path a live listener holds.
    pub fn bind(path: impl AsRef<Path>) -> io::Result<LocalListener> {
        let name = path.as_ref().to_path_buf();
        let pipe = create_pipe_instance(&name, true).map_err(|error| {
            if os_error_is(&error, ERROR_ACCESS_DENIED) || os_error_is(&error, ERROR_PIPE_BUSY) {
                io::Error::new(io::ErrorKind::AddrInUse, error)
            } else {
                error
            }
        })?;
        Ok(LocalListener {
            pending: Mutex::new(PendingConnect::new(pipe)?),
            name,
        })
    }
}
