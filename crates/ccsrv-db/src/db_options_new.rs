use super::{DbEncryption, DbOptions, ProductName};

impl DbOptions {
    pub fn new(product: ProductName) -> Self {
        DbOptions { product, encryption: DbEncryption::FileDecides, install_key_backup: None }
    }
}
