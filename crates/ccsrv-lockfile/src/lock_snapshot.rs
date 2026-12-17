//! One read of a lock file.

/// A lock file's bytes and the file they came from (`dev`, `ino`), read through one handle. Two snapshots are
/// the same lock on Unix only with the same bytes in the same file. Elsewhere the identity is zero
/// and only the bytes are compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockSnapshot {
    pub raw: String,
    pub dev: u64,
    pub ino: u64,
}
