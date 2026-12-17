//! `Db::open`.

use super::{is_local_disk, Db, DbError, OpenMode};
use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SchemaDeclaration, SqliteStorage, Storage};
use std::path::Path;

/// Writers and readers wait this long for another writer before failing (`DbError::Busy`).
const BUSY_TIMEOUT_SECS: f64 = 30.0;

impl Db {
    /// Opens the database at `path` for `schema`. The folder must be on a local disk. `ReadOnly` refuses a
    /// missing file and any schema version but this one; `Write` creates the file (and its folder), migrates an
    /// older schema, and refuses a newer one.
    pub fn open(path: &Path, schema: &SchemaDeclaration, mode: OpenMode) -> Result<Db, DbError> {
        if mode == OpenMode::ReadOnly && !path.is_file() {
            return Err(DbError::Missing(path.to_path_buf()));
        }
        if let Some(folder) = path.parent() {
            if mode == OpenMode::Write {
                std::fs::create_dir_all(folder).map_err(|e| DbError::Backend(format!("{}: {e}", folder.display())))?;
            }
            if let Err(file_system) = is_local_disk(folder) {
                return Err(DbError::NotLocal { path: path.to_path_buf(), file_system });
            }
        }
        // Two processes opening a new database at once both create its estate key; the second then fails to read
        // the first's half-written key. Opening is serialized by an exclusive lock on `<path>.open-lock`, held until
        // the open returns (a reader of an existing file never creates anything, so it takes no lock).
        let _open_lock = if mode == OpenMode::Write { Some(open_lock(path)?) } else { None };
        let text = path.to_str().ok_or_else(|| DbError::Backend(format!("not UTF-8: {}", path.display())))?;
        let backend = BackendConfiguration::Sqlite { path: text.to_string(), busy_timeout_secs: BUSY_TIMEOUT_SECS };
        let storage = SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend))
            .map_err(|e| DbError::Backend(e.to_string()))?;
        let db = Db { path: path.to_path_buf(), storage, schema: schema.clone() };
        let found = db.schema_version()?;
        if found > schema.version {
            return Err(DbError::Newer { path: path.to_path_buf(), found, ours: schema.version });
        }
        if mode == OpenMode::ReadOnly && found < schema.version {
            return Err(DbError::Older { path: path.to_path_buf(), found, ours: schema.version });
        }
        db.storage.open(schema).map_err(|e| DbError::Backend(e.to_string()))?;
        Ok(db)
    }
}

/// The exclusive lock that serializes opening the database at `path`; released when the returned file is dropped.
fn open_lock(path: &Path) -> Result<std::fs::File, DbError> {
    let lock_path = path.with_extension("open-lock");
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock_path)
        .map_err(|e| DbError::Backend(format!("{}: {e}", lock_path.display())))?;
    file.lock().map_err(|e| DbError::Backend(format!("{}: {e}", lock_path.display())))?;
    Ok(file)
}
