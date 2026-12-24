//! A tool's database: opened one way by every tool (busy timeout, write-ahead log, schema version checked, a newer
//! schema refused), written only in immediate transactions, read from an existing file only, and refused on a
//! network or host-shared folder. Built on Moot's PersistenceKit. Usable on its own, with no server crate.

mod db;
mod db_error;
mod db_error_display;
mod db_open;
mod db_read;
mod db_schema_version;
mod db_vacuum;
mod db_write;
mod is_local_disk;
mod missing_tables_rows;
mod open_mode;
mod values;
pub use db::Db;
pub use db_error::DbError;
pub use is_local_disk::is_local_disk;
pub use open_mode::OpenMode;
pub use persistence_kit;
pub use values::{int_of, text_of};
#[cfg(test)]
mod db_tests;
#[cfg(test)]
mod values_tests;
