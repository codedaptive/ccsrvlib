//! `InstallStamp::read`.

use super::InstallStamp;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::Path;

impl InstallStamp {
    /// Reads the executable's metadata, following symlinks and preserving metadata errors. Off unix `dev` and
    /// `ino` are 0: Windows has no usable inode (the fork's `statInode` is null there), so the stamp compares
    /// size and mtime.
    pub fn read(path: &Path) -> std::io::Result<InstallStamp> {
        let metadata = std::fs::metadata(path)?;
        Ok(InstallStamp {
            #[cfg(unix)]
            dev: metadata.dev(),
            #[cfg(unix)]
            ino: metadata.ino(),
            #[cfg(not(unix))]
            dev: 0,
            #[cfg(not(unix))]
            ino: 0,
            size: metadata.len(),
            mtime: metadata.modified().ok(),
        })
    }
}
