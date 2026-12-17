//! Node's `path.resolve(base, given)` for the server: an absolute path, normalised without touching the disk.

use std::path::{Component, Path, PathBuf};

/// `given` when absolute, else `base` joined with it, then lexically normalised: `.` segments dropped, `..`
/// removes the segment before it and never climbs above the root. No filesystem access, so links are kept as
/// spelled (the repo anchor compares canonical forms separately).
pub fn resolve_path(base: &Path, given: &Path) -> PathBuf {
    let joined = if given.is_absolute() {
        given.to_path_buf()
    } else {
        base.join(given)
    };
    let mut out = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                // `pop` refuses to remove the root, which is the "never above the root" rule.
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}
