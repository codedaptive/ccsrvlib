//! `create_owner_only_file`: a new file that only the current user can open.
//!
//! Uses `unsafe` twice: `CreateFileW`, and taking ownership of the handle it returns.

use super::{wide_name, OwnerOnlyDescriptor};
use std::fs::File;
use std::io;
use std::os::windows::io::FromRawHandle;
use std::path::Path;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{GENERIC_WRITE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE,
};

/// Creates `path`, which must not exist, open for writing, with `OwnerOnlyDescriptor::new`'s descriptor: the
/// current user owns it and is the only SID with an ACE, from the moment it exists. The access, sharing and
/// disposition are those std's `OpenOptions::new().write(true).create_new(true)` passes, which cannot take a
/// descriptor. A file already at `path` is an error of kind `AlreadyExists` and is left as it is.
pub fn create_owner_only_file(path: &Path) -> io::Result<File> {
    let descriptor = OwnerOnlyDescriptor::new()?;
    let name = wide_name(path);
    // SAFETY: name is NUL-terminated UTF-16 and descriptor's attributes stay valid while descriptor lives; both
    // outlive the call, and a null template handle is allowed.
    let handle = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            descriptor.attributes(),
            CREATE_NEW,
            FILE_ATTRIBUTE_NORMAL,
            null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: handle is the fresh, valid file handle the call opened, which nothing else owns.
    Ok(unsafe { File::from_raw_handle(handle) })
}
