use super::DbError;
use std::path::Path;

pub(crate) fn open_lock(path: &Path) -> Result<std::fs::File, DbError> {
    let lock_path = path.with_extension("open-lock");
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock_path)
        .map_err(|e| DbError::Backend(format!("{}: {e}", lock_path.display())))?;
    file.lock().map_err(|e| DbError::Backend(format!("{}: {e}", lock_path.display())))?;
    Ok(file)
}
