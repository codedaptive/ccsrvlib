use super::{is_local_disk, Db, DbError, OpenMode};
use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SchemaDeclaration, SqliteStorage, Storage};
use std::path::Path;

const BUSY_TIMEOUT_SECS: f64 = 30.0;

impl Db {
    /// Opens the database at `path` for `schema`. The folder must be on a local disk. `ReadOnly` refuses a
    /// missing file and any schema version but this one. It runs no DDL, refuses writes, and reads a declared table
    /// missing from the file as empty; the file changes only when SQLite rolls back a hot journal a crashed writer
    /// left, and an empty `-wal` and a `-shm` may appear beside a WAL database. `Write` creates the file (and its folder), migrates an older schema, and refuses a newer one.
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
        let _open_lock = if mode == OpenMode::Write { Some(open_lock(path)?) } else { None };
        let text = path.to_str().ok_or_else(|| DbError::Backend(format!("not UTF-8: {}", path.display())))?;
        let backend = BackendConfiguration::Sqlite { path: text.to_string(), busy_timeout_secs: BUSY_TIMEOUT_SECS };
        let config = EstateConfiguration::new(RowKey::nil(), backend);
        let storage = match mode {
            OpenMode::Write => SqliteStorage::new(config).map_err(|e| DbError::Backend(e.to_string()))?,
            OpenMode::ReadOnly => SqliteStorage::admit(config)
                .map_err(|e| DbError::Backend(e.to_string()))?
                .ok_or_else(|| DbError::Missing(path.to_path_buf()))?,
        };
        let mut db = Db { path: path.to_path_buf(), storage, schema: schema.clone(), missing: Vec::new() };
        let found = db.schema_version()?;
        if found > schema.version {
            return Err(DbError::Newer { path: path.to_path_buf(), found, ours: schema.version });
        }
        match mode {
            OpenMode::Write => db.storage.open(schema).map_err(|e| DbError::Backend(e.to_string()))?,
            OpenMode::ReadOnly => open_read_only(&mut db, found)?,
        }
        Ok(db)
    }
}

fn open_read_only(db: &mut Db, found: i32) -> Result<(), DbError> {
    if found < db.schema.version {
        return Err(DbError::Older { path: db.path.clone(), found, ours: db.schema.version });
    }
    for table in &db.schema.tables {
        if !db.storage.table_exists(&table.name).map_err(|e| DbError::Backend(e.to_string()))? {
            db.missing.push(table.name.clone());
        }
    }
    let mut narrowed = db.schema.clone();
    narrowed.tables.retain(|table| !db.missing.contains(&table.name));
    db.storage.open_existing(&narrowed).map_err(|e| DbError::Backend(e.to_string()))
}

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
