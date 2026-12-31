use super::{product_key_backup, DbEncryption, DbError, DbOptions};
use ccstorlib::persistence_kit::InstallKeyBackup;
use std::ffi::OsString;

pub(crate) fn key_backup_for(
    options: &DbOptions,
    home: impl FnOnce() -> Option<OsString>,
) -> Result<Option<InstallKeyBackup>, DbError> {
    if options.encryption == DbEncryption::Off {
        return Ok(None);
    }
    match &options.install_key_backup {
        Some(chosen) => Ok(Some(chosen.clone())),
        None => product_key_backup(&options.product, home()).map(Some),
    }
}
