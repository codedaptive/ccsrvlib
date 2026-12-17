//! `dacl_sddl`: test support, a security descriptor's DACL in SDDL form, for the tests that read one back.
//!
//! Uses `unsafe` three times: `ConvertSecurityDescriptorToStringSecurityDescriptorW`, reading the string it
//! returns, and freeing that string.

use std::io;
use std::ptr::{null_mut, slice_from_raw_parts};
use windows_sys::core::PWSTR;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR};

/// The DACL part (`D:…`) of `descriptor` as SDDL; panics when the system cannot convert it.
///
/// # Safety
/// `descriptor` points to a valid security descriptor for the whole call.
pub unsafe fn dacl_sddl(descriptor: PSECURITY_DESCRIPTOR) -> String {
    let mut wide: PWSTR = null_mut();
    // SAFETY: descriptor is a valid descriptor for the call; wide receives a NUL-terminated string the system
    // allocates, and a null length pointer is allowed.
    let converted = unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            descriptor,
            SDDL_REVISION_1,
            DACL_SECURITY_INFORMATION,
            &mut wide,
            null_mut(),
        )
    };
    assert_ne!(converted, 0, "{}", io::Error::last_os_error());
    // SAFETY: wide is NUL-terminated, so every unit up to the NUL is readable; it is read before it is freed.
    let text = unsafe {
        let len = (0..).take_while(|&i| *wide.add(i) != 0).count();
        String::from_utf16_lossy(&*slice_from_raw_parts(wide, len))
    };
    // SAFETY: the conversion allocated wide with LocalAlloc; it is freed once, here.
    unsafe { LocalFree(wide.cast()) };
    text
}
