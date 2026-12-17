//! Creates complete lock files and guards stale lock removal against competing takers.

pub mod create_lock_file;
mod file_identity;
mod lock_removal;
mod lock_snapshot;
pub mod remove_lock_if_unchanged;
pub mod snapshot_lock;
mod with_takeover_guard;
pub mod write_exclusive_temp;
pub use create_lock_file::create_lock_file;
pub use lock_removal::LockRemoval;
pub use lock_snapshot::LockSnapshot;
pub use remove_lock_if_unchanged::remove_lock_if_unchanged;
pub use snapshot_lock::snapshot_lock;
pub use with_takeover_guard::with_takeover_guard;
pub use write_exclusive_temp::write_exclusive_temp;

pub use ccsrv_process::*;
