//! Why a database call failed.

use std::path::PathBuf;

/// Every database failure, reported and never turned into a default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DbError {
    /// `ReadOnly` and no database exists at the path.
    Missing(PathBuf),
    /// The database's schema is newer than this program's: an older binary must not write it.
    Newer { path: PathBuf, found: i32, ours: i32 },
    /// `ReadOnly` and the database's schema is older than this program's.
    Older { path: PathBuf, found: i32, ours: i32 },
    /// The folder is on a network or host-shared file system, where SQLite's write-ahead log is unsafe.
    NotLocal { path: PathBuf, file_system: String },
    /// The database stayed busy past the busy timeout.
    Busy(String),
    /// Any other failure of the database or the kit.
    Backend(String),
}
