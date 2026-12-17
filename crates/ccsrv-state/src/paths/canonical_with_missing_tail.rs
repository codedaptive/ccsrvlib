//! The canonical spelling of a path that may not exist yet.

use super::{canonical_path, nearest_existing_directory, resolve_path};
use std::path::{Path, PathBuf};

/// The realpath of `p`'s nearest existing directory with the missing tail appended, so a not-yet-created path
/// under a linked parent still compares correctly against a canonical root. The absolute path when no ancestor
/// exists.
pub fn canonical_with_missing_tail(p: &Path) -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
    let absolute = resolve_path(&cwd, p);
    let Some(existing) = nearest_existing_directory(&absolute) else {
        return absolute;
    };
    let base = canonical_path(&existing);
    match absolute.strip_prefix(&existing) {
        Ok(tail) if !tail.as_os_str().is_empty() => base.join(tail),
        _ => base,
    }
}
