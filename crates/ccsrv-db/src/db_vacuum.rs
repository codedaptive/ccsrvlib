//! `Db::vacuum`.

use super::db_write::from_kit;
use super::{Db, DbError};
use ccstorlib::persistence_kit::{Storage, StorageError};

impl Db {
    /// Gives the space of deleted rows back to the disk: checkpoints the write-ahead log (TRUNCATE), runs VACUUM,
    /// and checkpoints again so the rewritten pages reach the file. Fails, and changes nothing, while a
    /// transaction is open on this database.
    pub fn vacuum(&self) -> Result<(), DbError> {
        self.storage
            .perform_maintenance(None, None)
            .map(|_| ())
            .map_err(|e| from_kit(StorageError::BackendError { underlying: e.to_string() }))
    }
}
