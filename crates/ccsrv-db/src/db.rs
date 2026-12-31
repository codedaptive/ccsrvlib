use ccstorlib::persistence_kit::{SchemaDeclaration, SqliteStorage};
use std::path::PathBuf;

/// One open database file and the schema it was opened with (`Db::open`). Every write goes through `Db::write`,
/// one immediate transaction each; reads through `Db::read`.
pub struct Db {
    pub path: PathBuf,
    pub(crate) storage: SqliteStorage,
    pub(crate) schema: SchemaDeclaration,
    pub(crate) missing: Vec<String>,
}
