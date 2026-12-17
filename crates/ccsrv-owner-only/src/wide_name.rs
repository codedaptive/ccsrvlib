//! `wide_name`: a path as the Windows API takes it.

use std::iter::once;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

/// `path` as NUL-terminated UTF-16.
pub fn wide_name(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(once(0)).collect()
}
