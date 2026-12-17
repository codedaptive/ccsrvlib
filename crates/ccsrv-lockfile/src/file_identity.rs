//! The file a lock's bytes came from.

use std::fs::Metadata;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

/// `(dev, ino)` of the file `meta` was read from, the identity a `LockSnapshot` carries.
#[cfg(unix)]
pub(crate) fn file_identity(meta: &Metadata) -> (u64, u64) {
    (meta.dev(), meta.ino())
}

/// `(0, 0)` off unix, as the fork's lock takeover reads no file identity on win32: two snapshots there compare
/// by their bytes alone.
#[cfg(not(unix))]
pub(crate) fn file_identity(_meta: &Metadata) -> (u64, u64) {
    (0, 0)
}
