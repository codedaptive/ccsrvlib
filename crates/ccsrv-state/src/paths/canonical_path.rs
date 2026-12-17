use super::resolve_path;
#[cfg(windows)]
use super::strip_win32_namespace_prefix;
use std::path::{Path, PathBuf};

pub fn canonical_path(p: &Path) -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    let absolute = cwd.join(p);
    match std::fs::canonicalize(&absolute) {
        #[cfg(windows)]
        Ok(real) => strip_win32_namespace_prefix(&real),
        #[cfg(not(windows))]
        Ok(real) => real,
        Err(_) => resolve_path(&cwd, p),
    }
}
