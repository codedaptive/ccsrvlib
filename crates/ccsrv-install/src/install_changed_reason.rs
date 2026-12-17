//! Detecting removal or replacement of the server's executable.

use super::InstallStamp;
use std::path::Path;

/// Reports an absent path or changed metadata. ENOENT and ENOTDIR mean the executable path no longer resolves
/// (off unix, the error kind `NotFound`); other read failures do not establish removal, so they leave the
/// decision for the next check.
pub fn install_changed_reason(exe: &Path, started: &InstallStamp, version: &str) -> Option<String> {
    match InstallStamp::read(exe) {
        Err(error) if is_gone(&error) => Some(format!("Install removed ({} is gone)", exe.display())),
        Ok(current) if current != *started => {
            Some(format!("Install replaced (this daemon is v{version})"))
        }
        _ => None,
    }
}

#[cfg(unix)]
fn is_gone(error: &std::io::Error) -> bool {
    matches!(error.raw_os_error(), Some(libc::ENOENT | libc::ENOTDIR))
}

#[cfg(not(unix))]
fn is_gone(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::NotFound
}
