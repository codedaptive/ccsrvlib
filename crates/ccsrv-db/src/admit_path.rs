use super::refuse_keyed_for_off::refuse_keyed_for_off;
use super::{is_local_disk, DbEncryption, DbError, DbOptions, OpenMode};
use std::path::Path;

pub(crate) fn admit_path(path: &Path, mode: OpenMode, options: &DbOptions) -> Result<(), DbError> {
    if mode == OpenMode::ReadOnly && !path.is_file() {
        return Err(DbError::Missing(path.to_path_buf()));
    }
    if let Some(folder) = path.parent() {
        if mode == OpenMode::Write {
            std::fs::create_dir_all(folder).map_err(|e| DbError::Backend(format!("{}: {e}", folder.display())))?;
        }
        if let Err(file_system) = is_local_disk(folder) {
            return Err(DbError::NotLocal { path: path.to_path_buf(), file_system });
        }
    }
    if options.encryption == DbEncryption::Off {
        refuse_keyed_for_off(path)?;
    }
    Ok(())
}
