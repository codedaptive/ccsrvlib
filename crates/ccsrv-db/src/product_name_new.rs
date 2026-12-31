use super::{DbError, ProductName};

impl ProductName {
    pub fn new(name: impl Into<String>) -> Result<ProductName, DbError> {
        let name = name.into();
        if name.is_empty() || !name.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-')) {
            return Err(DbError::KeyBackup(format!(
                "the product name {name:?} cannot name a backup; use lowercase letters, digits and '-' only, at least \
                 one"
            )));
        }
        Ok(ProductName(name))
    }
}
