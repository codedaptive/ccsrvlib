//! What `remove_lock_if_unchanged` did.

/// The outcome of removing a lock judged stale, as the fork's: `Removed` (the judged file was still in place
/// and is gone now), `Gone` (someone else removed it), `Changed` (another file is in place, it cannot be read,
/// or the removal itself failed: left untouched) or `Busy` (another live taker holds the guard; nothing was
/// touched). Whatever the outcome, the caller retries its own exclusive create, which decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockRemoval {
    Removed,
    Gone,
    Changed,
    Busy,
}
