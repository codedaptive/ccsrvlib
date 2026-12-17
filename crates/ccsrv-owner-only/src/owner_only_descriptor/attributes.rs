//! `OwnerOnlyDescriptor::attributes`: the attributes to hand to a call.

use super::OwnerOnlyDescriptor;
use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;

impl OwnerOnlyDescriptor {
    /// The attributes to pass where a call takes a `SECURITY_ATTRIBUTES` pointer. The reference borrows self,
    /// so the descriptor it points to lives as long as the reference.
    pub fn attributes(&self) -> &SECURITY_ATTRIBUTES {
        &self.attributes
    }
}
