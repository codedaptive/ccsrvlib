//! `os_error_is`: matching an I/O error to one Windows error code.

use std::io;
use windows_sys::Win32::Foundation::WIN32_ERROR;

/// Whether `error` is the OS error `code`.
pub(super) fn os_error_is(error: &io::Error, code: WIN32_ERROR) -> bool {
    error
        .raw_os_error()
        .is_some_and(|raw| u32::try_from(raw) == Ok(code))
}
