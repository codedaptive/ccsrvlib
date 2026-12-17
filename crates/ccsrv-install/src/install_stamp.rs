//! Metadata for comparing the executable at its recorded path.

use std::time::SystemTime;

/// Device and inode identify the file; size and modification time can reveal a rewrite in place. This metadata
/// is not a content hash, so it cannot detect every rewrite. A change stands in for the fork's version difference:
/// this single-binary install cannot read the new binary's version without running it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallStamp {
    pub dev: u64,
    pub ino: u64,
    pub size: u64,
    pub mtime: Option<SystemTime>,
}
