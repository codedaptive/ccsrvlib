//! `owner_only_folder_sddl`: the SDDL of a folder descriptor that one user owns and whose DACL allows only that
//! user, the folder's contents included.

/// `owner_only_sddl` with the ACE inherited by files (`OI`) and folders (`CI`) created under the folder, so
/// everything later created there allows only `sid` without a descriptor of its own. The DACL stays protected
/// (`P`): the folder takes nothing from its parent.
pub fn owner_only_folder_sddl(sid: &str) -> String {
    format!("O:{sid}D:P(A;OICI;GA;;;{sid})")
}
