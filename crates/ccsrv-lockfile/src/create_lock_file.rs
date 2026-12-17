//! Creating a pid lock in one step.

use super::write_exclusive_temp;
use std::io::{ErrorKind, Write};
use std::path::Path;

/// Creates `path` holding `body`, private to the user (mode 0600 on unix; on Windows owned by the user, who is
/// the only SID with an ACE; elsewhere the default permissions), exclusively, as the fork's `createLockFile`: the
/// body goes to a private temp file that is hard-linked into place, so the lock is that same file and keeps its
/// access. `link` fails if the target exists, so the lock appears in one step already complete, and a reader
/// never sees it empty (it could take that for a dead holder's and remove the winner's lock). True when this call
/// created it, false when a lock was already there. A filesystem without hard links (FAT, some network mounts)
/// gets an exclusive create, just as private, with the body written in a second step; there a reader can see the
/// lock partly written for a moment. The temp file is removed on every path. Other errors (no directory, no
/// permission) are returned.
pub fn create_lock_file(path: &Path, body: &str) -> std::io::Result<bool> {
    let tmp = write_exclusive_temp(path, body)?;
    let linked = std::fs::hard_link(&tmp, path);
    let _ = std::fs::remove_file(&tmp);
    match linked {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(_) => create_exclusively(path, body),
    }
}

/// The no-hard-links path: an exclusive create, private as `create_lock_file`'s doc says, then the body. False
/// when the file already exists.
fn create_exclusively(path: &Path, body: &str) -> std::io::Result<bool> {
    #[cfg(windows)]
    let created = ccsrv_owner_only::create_owner_only_file(path);
    #[cfg(not(windows))]
    let created = {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        options.open(path)
    };
    match created {
        Ok(mut file) => file.write_all(body.as_bytes()).map(|_| true),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}
