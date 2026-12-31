use std::path::PathBuf;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DbError {
    Missing(PathBuf),
    Newer { path: PathBuf, found: i32, ours: i32 },
    Older { path: PathBuf, found: i32, ours: i32 },
    NotLocal { path: PathBuf, file_system: String },
    EncryptionOff { path: PathBuf, why: String },
    KeyBackup(String),
    Busy(String),
    Backend(String),
}
