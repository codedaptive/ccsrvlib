//! `Db::write`.

use super::{Db, DbError};
use persistence_kit::{IsolationLevel, RowStore, Storage};

impl Db {
    /// Runs `block` in one immediate transaction (`BEGIN IMMEDIATE`: the write lock is taken first, so no write
    /// inside it can fail busy halfway), committing when it returns Ok and rolling back otherwise. The schema
    /// version is checked inside the transaction first, so a program older than a migration that ran meanwhile
    /// writes nothing.
    pub fn write<T>(&self, block: impl FnOnce(&dyn RowStore) -> Result<T, DbError>) -> Result<T, DbError> {
        let mut block = Some(block);
        let mut answer: Option<Result<T, DbError>> = None;
        let ours = self.schema.version;
        let outcome = self.storage.transaction(IsolationLevel::Serializable, &mut |tx| {
            let found = self.schema_version().map_err(to_kit)?;
            if found != ours {
                answer = Some(Err(DbError::Newer { path: self.path.clone(), found, ours }));
                return Err(to_kit(DbError::Newer { path: self.path.clone(), found, ours }));
            }
            let rows = tx.row_store();
            let result = (block.take().expect("the block runs once"))(&*rows);
            let failed = result.is_err();
            answer = Some(result);
            if failed {
                return Err(persistence_kit::StorageError::BackendError { underlying: "rolled back".into() });
            }
            Ok(())
        });
        match (outcome, answer) {
            (_, Some(Err(e))) => Err(e),
            (Ok(()), Some(Ok(value))) => Ok(value),
            (Err(e), _) => Err(from_kit(e)),
            (Ok(()), None) => Err(DbError::Backend("the transaction ran nothing".into())),
        }
    }
}

fn to_kit(e: DbError) -> persistence_kit::StorageError {
    persistence_kit::StorageError::BackendError { underlying: e.to_string() }
}

/// A kit error as a `DbError`: busy when SQLite said so.
pub(crate) fn from_kit(e: persistence_kit::StorageError) -> DbError {
    let text = e.to_string();
    if text.contains("database is locked") || text.contains("busy") {
        DbError::Busy(text)
    } else {
        DbError::Backend(text)
    }
}
