use super::{DbError, ProductName};
#[cfg(not(windows))]
use ccstorlib::estate_encryption::{platform_default_from_home_in_folder, MigrationError};
use ccstorlib::persistence_kit::InstallKeyBackup;
use std::ffi::OsString;

#[cfg(windows)]
pub fn product_key_backup(product: &ProductName, _home: Option<OsString>) -> Result<InstallKeyBackup, DbError> {
    Ok(InstallKeyBackup::Registry { subkey: format!("Software\\Codedaptive\\{}\\InstallKeyBackup", product.0) })
}

#[cfg(not(windows))]
pub fn product_key_backup(product: &ProductName, home: Option<OsString>) -> Result<InstallKeyBackup, DbError> {
    platform_default_from_home_in_folder(home, &format!(".{}-key-backup", product.0)).map_err(|e| {
        DbError::KeyBackup(match e {
            MigrationError::InstallKeyUnavailable { detail, .. } => detail,
            other => other.to_string(),
        })
    })
}
