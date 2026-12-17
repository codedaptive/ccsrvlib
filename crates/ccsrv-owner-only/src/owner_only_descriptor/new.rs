//! `OwnerOnlyDescriptor::new`: the descriptor for the current user, for a file or a pipe.

use super::from_sddl::from_sddl;
use super::OwnerOnlyDescriptor;
use crate::{current_user_sid, owner_only_sddl};
use std::io;

impl OwnerOnlyDescriptor {
    /// The descriptor of `owner_only_sddl` for the current user's SID. Its ACE is not inheritable: a file or a
    /// pipe has no children, so the descriptor governs that one object.
    pub fn new() -> io::Result<OwnerOnlyDescriptor> {
        from_sddl(&owner_only_sddl(&current_user_sid()?))
    }
}
