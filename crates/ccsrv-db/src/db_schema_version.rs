//! `Db::schema_version`.

use super::{Db, DbError};
use ccstorlib::persistence_kit::Storage;

impl Db {
    /// The schema version the database records for this schema's kit id (0 for a new database).
    pub fn schema_version(&self) -> Result<i32, DbError> {
        self.storage
            .current_schema_version_for(&self.schema.kit_id)
            .map_err(|e| DbError::Backend(e.to_string()))
    }
}
