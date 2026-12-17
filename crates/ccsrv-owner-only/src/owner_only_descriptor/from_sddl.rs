//! `from_sddl`: an `OwnerOnlyDescriptor` built from SDDL text, shared by `new` and `for_folder`.
//!
//! Uses `unsafe` once: `ConvertStringSecurityDescriptorToSecurityDescriptorW`.

use super::OwnerOnlyDescriptor;
use std::io;
use std::iter::once;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::FALSE;
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;

/// The descriptor `sddl` describes, in attributes whose handle is not inheritable.
pub(super) fn from_sddl(sddl: &str) -> io::Result<OwnerOnlyDescriptor> {
    let sddl: Vec<u16> = sddl.encode_utf16().chain(once(0)).collect();
    let mut descriptor = null_mut();
    // SAFETY: sddl is NUL-terminated UTF-16 that outlives the call; descriptor receives one the system
    // allocates, and a null size pointer is allowed.
    if unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            null_mut(),
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(OwnerOnlyDescriptor {
        attributes: SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor,
            bInheritHandle: FALSE,
        },
    })
}
