//! `OwnerOnlyDescriptor::for_folder`: the descriptor for a folder whose contents inherit owner-only access.

use super::from_sddl::from_sddl;
use super::OwnerOnlyDescriptor;
use crate::{current_user_sid, owner_only_folder_sddl};
use std::io;

impl OwnerOnlyDescriptor {
    /// The descriptor of `owner_only_folder_sddl` for the current user's SID. Its ACE is inherited by the files
    /// and folders later created under the folder, so the files other code writes there with plain std calls
    /// (builder.log, server.log, the http-port and maintenance records) allow only the user with no per-file
    /// edit. Files written through `write_exclusive_temp` (sync's registry records among them) carry `new`'s
    /// descriptor of their own. Files and pipes use `new`, whose ACE does not inherit, since they have no
    /// children.
    pub fn for_folder() -> io::Result<OwnerOnlyDescriptor> {
        from_sddl(&owner_only_folder_sddl(&current_user_sid()?))
    }
}
