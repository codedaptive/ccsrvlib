use super::db_write::from_kit;
use super::missing_tables_rows::MissingTablesRows;
use super::{Db, DbError};
use ccstorlib::persistence_kit::{RowStore, Storage, StorageError};

impl Db {
    /// Runs `block` with the database's rows for reading. Declared tables absent at a `ReadOnly` open read as empty.
    pub fn read<T>(&self, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>) -> Result<T, DbError> {
        block(&MissingTablesRows { inner: self.storage.row_store(), missing: &self.missing })
    }

    /// A kit error from a read or write inside a block, as a `DbError`.
    pub fn kit(e: StorageError) -> DbError {
        from_kit(e)
    }
}
