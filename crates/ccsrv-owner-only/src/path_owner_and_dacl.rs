//! `path_owner_and_dacl`: test support, a file or folder's owner and DACL read back from the system.
//!
//! Uses `unsafe` three times: `GetNamedSecurityInfoW`, reading the owner and DACL out of the descriptor it
//! returns (`is_current_user`, `dacl_sddl`), and freeing that descriptor.

use super::{dacl_sddl, is_current_user, wide_name};
use std::path::Path;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{GetNamedSecurityInfoW, SE_FILE_OBJECT};
use windows_sys::Win32::Security::{DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION};

/// Whether the owner of the file or folder at `path` is the current user; and its DACL in SDDL form. Panics
/// when the system cannot read them.
pub fn path_owner_and_dacl(path: &Path) -> (bool, String) {
    let name = wide_name(path);
    let (mut owner, mut descriptor) = (null_mut(), null_mut());
    // SAFETY: name is NUL-terminated UTF-16 that outlives the call; the owner and the DACL are asked for, the
    // out pointers the call need not fill may be null, descriptor receives one the system allocates, and owner
    // points into it.
    let status = unsafe {
        GetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner,
            null_mut(),
            null_mut(),
            null_mut(),
            &mut descriptor,
        )
    };
    assert_eq!(status, 0, "GetNamedSecurityInfoW failed on {}", path.display());
    assert!(!owner.is_null(), "{} has an owner", path.display());
    // SAFETY: owner points into descriptor, which the call filled and which lives until it is freed below.
    let (owned_by_user, dacl) = unsafe { (is_current_user(owner), dacl_sddl(descriptor)) };
    // SAFETY: GetNamedSecurityInfoW allocated descriptor with LocalAlloc; it is freed once, here, after owner's
    // last use.
    unsafe { LocalFree(descriptor) };
    (owned_by_user, dacl)
}
