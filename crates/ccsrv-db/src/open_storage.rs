use super::key_backup_for::key_backup_for;
use super::{DbEncryption, DbError, DbOptions, OpenMode};
use ccstorlib::persistence_kit::{BackendConfiguration, EstateConfiguration, EstateEncryptionConfig, RowKey, SqliteStorage};
use std::path::Path;

const BUSY_TIMEOUT_SECS: f64 = 30.0;

pub(crate) fn open_storage(path: &Path, mode: OpenMode, options: &DbOptions) -> Result<SqliteStorage, DbError> {
    let text = path.to_str().ok_or_else(|| DbError::Backend(format!("not UTF-8: {}", path.display())))?;
    let backend = BackendConfiguration::Sqlite { path: text.to_string(), busy_timeout_secs: BUSY_TIMEOUT_SECS };
    let mut config = EstateConfiguration::new(RowKey::nil(), backend);
    if options.encryption == DbEncryption::Off {
        config.encryption_config = EstateEncryptionConfig::off();
    }
    if let Some(backup) = key_backup_for(options, || std::env::var_os("HOME"))? {
        config = config.with_install_key_backup(backup);
    }
    match mode {
        OpenMode::Write => SqliteStorage::new(config).map_err(|e| DbError::Backend(e.to_string())),
        OpenMode::ReadOnly => SqliteStorage::admit(config)
            .map_err(|e| DbError::Backend(e.to_string()))?
            .ok_or_else(|| DbError::Missing(path.to_path_buf())),
    }
}
