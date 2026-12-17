//! `create_owner_only_dir_all`: a folder and its missing parents, each with owner-only access its contents
//! inherit.
//!
//! Uses `unsafe` once: `CreateDirectoryW`.

use super::{wide_name, OwnerOnlyDescriptor};
use std::io;
use std::path::Path;
use windows_sys::Win32::Foundation::ERROR_ALREADY_EXISTS;
use windows_sys::Win32::Storage::FileSystem::CreateDirectoryW;

/// Creates `path` and every missing parent, top-down, as std's `create_dir_all` does, each with
/// `OwnerOnlyDescriptor::for_folder`'s descriptor. A folder that already exists is not touched and keeps its
/// ACL; a root or a prefix is never created. A folder another process creates first counts as created.
pub fn create_owner_only_dir_all(path: &Path) -> io::Result<()> {
    let missing: Vec<&Path> = path
        .ancestors()
        .take_while(|dir| dir.parent().is_some() && !dir.is_dir())
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    let descriptor = OwnerOnlyDescriptor::for_folder()?;
    missing
        .iter()
        .rev()
        .try_for_each(|dir| create_one(dir, &descriptor))
}

/// Creates the one folder `dir`; success too when `dir` is a folder already.
fn create_one(dir: &Path, descriptor: &OwnerOnlyDescriptor) -> io::Result<()> {
    let name = wide_name(dir);
    // SAFETY: name is NUL-terminated UTF-16 and descriptor's attributes stay valid while descriptor lives; both
    // outlive the call.
    if unsafe { CreateDirectoryW(name.as_ptr(), descriptor.attributes()) } != 0 {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(ERROR_ALREADY_EXISTS as i32) && dir.is_dir() {
        return Ok(());
    }
    Err(error)
}
