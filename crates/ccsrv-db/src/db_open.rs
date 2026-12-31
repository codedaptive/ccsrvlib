use super::admit_path::admit_path;
use super::open_lock::open_lock;
use super::open_storage::open_storage;
use super::refuse_newer::refuse_newer;
use super::{Db, DbError, DbOptions, OpenMode};
use ccstorlib::persistence_kit::{SchemaDeclaration, Storage, StorageError};
use std::path::Path;

impl Db {
    pub fn open(
        path: &Path,
        schema: &SchemaDeclaration,
        mode: OpenMode,
        options: &DbOptions,
    ) -> Result<Db, DbError> {
        admit_path(path, mode, options)?;
        let _open_lock = if mode == OpenMode::Write { Some(open_lock(path)?) } else { None };
        let storage = open_storage(path, mode, options)?;
        let found = refuse_newer(path, &storage, schema)?;
        let mut db = Db { path: path.to_path_buf(), storage, schema: schema.clone(), missing: Vec::new() };
        match mode {
            OpenMode::Write => db.storage.open(schema).map_err(|e| from_open_error(path, e))?,
            OpenMode::ReadOnly => open_read_only(&mut db, found)?,
        }
        Ok(db)
    }
}

fn from_open_error(path: &Path, e: StorageError) -> DbError {
    match e {
        StorageError::FrozenSchemaRequiresMigration { stored_version, declared_version, .. } => {
            DbError::Older { path: path.to_path_buf(), found: stored_version, ours: declared_version }
        }
        e => DbError::Backend(e.to_string()),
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
