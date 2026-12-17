//! `Db::read`.

use super::db_write::from_kit;
use super::{Db, DbError};
use persistence_kit::{RowStore, Storage, StorageError};

impl Db {
    /// Runs `block` with the database's rows for reading.
    pub fn read<T>(&self, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>) -> Result<T, DbError> {
        let rows = self.storage.row_store();
        block(&*rows)
    }

    /// A kit error from a read or write inside a block, as a `DbError`.
    pub fn kit(e: StorageError) -> DbError {
        from_kit(e)
    }
}
