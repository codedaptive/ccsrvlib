//! The plain spelling of a Win32 namespace path, as a path.

use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use super::strip_win32_namespace_prefix_wide;

/// `path` without its `\\?\` or `\\.\` prefix, by the rule in `strip_win32_namespace_prefix_wide`, applied to
/// the path's UTF-16 units so a name that is not valid Unicode keeps every unit. Windows only; its callers
/// (`native_real_path`, `sensitive_directory_refusal_with_home` and `git::canonical_path`) apply it on Windows
/// only, as the fork does.
pub fn strip_win32_namespace_prefix(path: &Path) -> PathBuf {
    let units: Vec<u16> = path.as_os_str().encode_wide().collect();
    PathBuf::from(OsString::from_wide(&strip_win32_namespace_prefix_wide(&units)))
}
