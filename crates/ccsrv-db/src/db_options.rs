use super::{DbEncryption, ProductName};
use ccstorlib::persistence_kit::InstallKeyBackup;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbOptions {
    pub(crate) product: ProductName,
    pub(crate) encryption: DbEncryption,
    pub(crate) install_key_backup: Option<InstallKeyBackup>,
}
