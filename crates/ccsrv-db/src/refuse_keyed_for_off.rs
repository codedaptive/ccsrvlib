use super::DbError;
use ccstorlib::estate_encryption::{detect_estate_file_state, EstateFileState};
use ccstorlib::persistence_kit::install_key_path_occupied;
use std::path::Path;

pub(crate) fn refuse_keyed_for_off(path: &Path) -> Result<(), DbError> {
    let folder = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    if install_key_path_occupied(folder) {
        return Err(DbError::EncryptionOff {
            path: path.to_path_buf(),
            why: format!("something is at {}", folder.join("db.key").display()),
        });
    }
    match detect_estate_file_state(path) {
        EstateFileState::Absent | EstateFileState::Empty | EstateFileState::Plaintext => Ok(()),
        EstateFileState::Ciphertext => Err(DbError::EncryptionOff {
            path: path.to_path_buf(),
            why: "the file is not a plaintext SQLite database".into(),
        }),
    }
}
