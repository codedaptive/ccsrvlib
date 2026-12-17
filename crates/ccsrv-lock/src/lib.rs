//! Pid lock files with atomic stale-lock takeover, process liveness, and (on Windows) owner-only security for
//! the files, folders and pipes a server creates.

pub use ccsrv_lockfile as lockfile;
#[cfg(windows)]
pub use ccsrv_owner_only as owner_only;
