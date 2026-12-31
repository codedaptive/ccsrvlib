use super::DbError;
use ccstorlib::persistence_kit::{SchemaDeclaration, SqliteStorage, Storage};
use std::path::Path;

pub(crate) fn refuse_newer(path: &Path, storage: &SqliteStorage, schema: &SchemaDeclaration) -> Result<i32, DbError> {
    let found = storage.current_schema_version_for(&schema.kit_id).map_err(|e| DbError::Backend(e.to_string()))?;
    if found > schema.version {
        return Err(DbError::Newer { path: path.to_path_buf(), found, ours: schema.version });
    }
    Ok(found)
}
