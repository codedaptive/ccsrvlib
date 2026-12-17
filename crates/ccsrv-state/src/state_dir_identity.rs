//! The identity of a state dir.

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// `dev:ino` of `dir` on unix, its lower-cased canonical path elsewhere (Windows has no usable inode, and its
/// paths fold case), or None while it does not exist (nothing can serve it yet). The key the socket name and
/// the lock record are judged by, as the fork's `getStateDirIdentity`: on unix one directory reached by two
/// spellings (a macOS firmlink, a bind mount) is one state dir, and a copy of it (cp -r, rsync) is another;
/// off unix only the path tells state dirs apart. Not proof of who serves: the pid and the socket hello decide
/// that.
pub fn state_dir_identity(dir: &Path) -> Option<String> {
    let meta = std::fs::metadata(dir).ok()?;
    #[cfg(unix)]
    {
        meta.is_dir()
            .then(|| format!("{}:{}", meta.dev(), meta.ino()))
    }
    #[cfg(not(unix))]
    {
        if !meta.is_dir() {
            return None;
        }
        std::fs::canonicalize(dir)
            .ok()
            .map(|path| path.to_string_lossy().to_lowercase())
    }
}
