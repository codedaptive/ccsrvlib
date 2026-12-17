//! A private temporary file beside the lock.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Writes `text` to a new file beside `target` (`<target>.<pid>.<nanos>.<n>.tmp`) and returns its path. The file
/// is private to the user from the moment it exists: mode 0600 on unix; on Windows `create_owner_only_file`'s
/// descriptor (the user owns it and is the only SID with an ACE); elsewhere the default permissions. A hard link
/// or rename of it keeps that, as it is the same file. The name is fresh per call and the file is created
/// exclusively, so racing writers, threads of one process included, never share one, and nothing planted at the
/// name is written through, as the fork's `writeExclusiveTemp`. On a write failure the file is removed.
pub fn write_exclusive_temp(target: &Path, text: &str) -> std::io::Result<PathBuf> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let mut name = target.as_os_str().to_owned();
    name.push(format!(".{}.{nanos}.{n}.tmp", std::process::id()));
    let path = PathBuf::from(name);
    #[cfg(windows)]
    let created = ccsrv_owner_only::create_owner_only_file(&path);
    #[cfg(not(windows))]
    let created = {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        options.open(&path)
    };
    let mut file = created?;
    if let Err(e) = file
        .write_all(text.as_bytes())
        .and_then(|_| file.sync_all())
    {
        let _ = std::fs::remove_file(&path);
        return Err(e);
    }
    Ok(path)
}
