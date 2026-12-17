//! `owner_only_sddl`: the SDDL of a descriptor that one user owns and whose DACL allows only that user.

/// Owner `sid` (`O:`), and a protected DACL (`P`: nothing inherited from a parent) with one ACE, allowing `sid`
/// generic all access (`GA`). `sid` is the only SID with an ACE. Naming the owner keeps the token's default owner,
/// which under an elevated token can be BUILTIN\Administrators, from getting the owner's implicit READ_CONTROL and
/// WRITE_DAC.
pub fn owner_only_sddl(sid: &str) -> String {
    format!("O:{sid}D:P(A;;GA;;;{sid})")
}
