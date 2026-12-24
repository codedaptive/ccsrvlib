use super::{DbError, ProductName};
use persistence_kit::InstallKeyBackup;
use std::ffi::OsString;

#[cfg(windows)]
pub fn product_key_backup(product: &ProductName, _home: Option<OsString>) -> Result<InstallKeyBackup, DbError> {
    Ok(InstallKeyBackup::Registry { subkey: format!("Software\\Codedaptive\\{}\\InstallKeyBackup", product.0) })
}

#[cfg(not(windows))]
pub fn product_key_backup(product: &ProductName, home: Option<OsString>) -> Result<InstallKeyBackup, DbError> {
    let home = match home {
        Some(home) if !home.is_empty() => std::path::PathBuf::from(home),
        _ => {
            return Err(DbError::KeyBackup(
                "HOME is not set, so there is no place to keep the install key backup; set HOME to your home \
                 directory and start again"
                    .into(),
            ))
        }
    };
    if !home.is_absolute() {
        return Err(DbError::KeyBackup(format!(
            "HOME is \"{}\", which is not an absolute path, so the install key backup folder would depend on the \
             current directory; set HOME to your home directory and start again",
            escape_control_scalars(&home.to_string_lossy())
        )));
    }
    Ok(InstallKeyBackup::Directory(home.join(format!(".{}-key-backup", product.0))))
}

#[cfg(not(windows))]
fn escape_control_scalars(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        if c.is_control()
            || matches!(
                c,
                '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{2028}'..='\u{2029}'
                    | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
            )
        {
            out.extend(c.escape_unicode());
        } else {
            out.push(c);
        }
    }
    out
}
