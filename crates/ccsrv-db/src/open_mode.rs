//! How a database is opened.

/// `Write` creates a missing database and migrates an older one; `ReadOnly` opens only an existing database at
/// exactly this schema version, and never creates or migrates one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenMode {
    Write,
    ReadOnly,
}
