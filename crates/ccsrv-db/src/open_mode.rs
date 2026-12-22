//! How a database is opened.

/// `Write` creates a missing database and migrates an older one; `ReadOnly` opens only an existing database at
/// exactly this schema version, runs no DDL, refuses writes, and reads a declared table missing from the file as
/// empty (the file changes only when SQLite rolls back a hot journal a crashed writer left).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenMode {
    Write,
    ReadOnly,
}
