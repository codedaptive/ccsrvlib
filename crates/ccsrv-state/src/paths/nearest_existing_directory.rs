//! The nearest existing directory at or above a path: git needs one to run in.

use super::resolve_path;
use std::path::{Path, PathBuf};

/// `p` (made absolute against the process's current directory) or its nearest ancestor that is an existing
/// directory. A file is not a directory, so a file's parent answers. None when no ancestor exists.
pub fn nearest_existing_directory(p: &Path) -> Option<PathBuf> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    let mut dir = resolve_path(&cwd, p);
    loop {
        if dir.is_dir() {
            return Some(dir);
        }
        if !dir.pop() {
            return None;
        }
    }
}
