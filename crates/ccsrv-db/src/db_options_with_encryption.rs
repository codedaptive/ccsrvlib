use super::{DbEncryption, DbOptions};

impl DbOptions {
    pub fn with_encryption(mut self, encryption: DbEncryption) -> Self {
        self.encryption = encryption;
        self
    }
}
