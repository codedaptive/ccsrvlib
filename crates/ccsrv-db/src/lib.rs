//! A tool's database: opened one way by every tool (busy timeout, write-ahead log, schema version checked, a newer
//! schema refused), written only in immediate transactions, read from an existing file only, and refused on a
//! network or host-shared folder. Built on Moot's PersistenceKit. Usable on its own, with no server crate.

mod admit_path;
mod db;
mod db_encryption;
mod db_error;
mod db_error_display;
mod db_open;
mod db_options;
mod db_options_new;
mod db_options_with_encryption;
mod db_options_with_install_key_backup;
mod db_read;
mod db_schema_version;
mod db_vacuum;
mod db_write;
mod is_local_disk;
mod key_backup_for;
mod missing_tables_rows;
mod open_lock;
mod open_mode;
mod open_storage;
mod product_key_backup;
mod product_name;
mod product_name_new;
mod refuse_keyed_for_off;
mod refuse_newer;
mod values;
pub use db::Db;
pub use db_encryption::DbEncryption;
pub use db_error::DbError;
pub use db_options::DbOptions;
pub use is_local_disk::is_local_disk;
pub use open_mode::OpenMode;
pub use ccstorlib::persistence_kit;
pub use product_key_backup::product_key_backup;
pub use product_name::ProductName;
pub use values::{int_of, text_of};
#[cfg(test)]
mod db_error_display_tests;
#[cfg(test)]
mod db_tests;
#[cfg(test)]
mod key_backup_for_tests;
#[cfg(test)]
mod product_key_backup_tests;
#[cfg(test)]
mod product_name_new_tests;
#[cfg(test)]
mod values_tests;
