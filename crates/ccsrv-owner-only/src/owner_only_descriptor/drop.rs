//! `Drop` for `OwnerOnlyDescriptor`.
//!
//! Uses `unsafe` once: freeing the descriptor.

use super::OwnerOnlyDescriptor;
use windows_sys::Win32::Foundation::LocalFree;

impl Drop for OwnerOnlyDescriptor {
    fn drop(&mut self) {
        // SAFETY: ConvertStringSecurityDescriptorToSecurityDescriptorW allocated the descriptor with LocalAlloc;
        // it is freed once, here.
        unsafe { LocalFree(self.attributes.lpSecurityDescriptor) };
    }
}
