//! The guard every removal of another's lock runs under.

use super::file_identity::file_identity;
use super::{create_lock_file, is_process_alive, snapshot_lock, LockSnapshot};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

/// Waits while another taker holds the guard, 192 ms in all: a guard is held for one compare and one unlink,
/// so this outlasts a normal holder while bounding the wait.
const BUSY_RETRY_MS: [u64; 6] = [2, 5, 10, 25, 50, 100];

/// A guard last written longer ago than this is stale whatever pid it names: its taker was killed inside it
/// and the pid may have been reused. Far above any real hold (one compare and one unlink), so that a taker
/// descheduled on a loaded machine is not cleared mid-hold, which would reopen the race the guard closes.
const STALE_GUARD: Duration = Duration::from_secs(50);

/// Guards this process holds or is taking now: a nested or concurrent takeover of the same lock by this
/// process is busy, never a stale guard of its own. A guard is recorded here before it is created, so no
/// other thread of this process can read it as a leftover of this pid.
static HELD: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Runs `f` while holding `<lock>.takeover`, created exclusively with this pid as its body, as the fork's
/// `withTakeoverGuard`; None (busy) without running `f` when another live taker holds it after the bounded
/// retries, when this process already holds it, or when it cannot be created at all. A guard left by a dead
/// taker, or older than 50 s whatever its pid, is cleared and the create tried again; a young empty or
/// malformed one is held (a taker between its create and its write). The guard is removed afterwards, also
/// when `f` panics, and only while it is still the file this call created. `f` must be brief.
pub fn with_takeover_guard<T>(lock: &Path, f: impl FnOnce() -> T) -> Option<T> {
    let mut name = lock.as_os_str().to_owned();
    name.push(".takeover");
    let guard = PathBuf::from(name);
    {
        let mut held = held();
        if held.contains(&guard) {
            return None;
        }
        held.push(guard.clone());
    }
    if !acquire(&guard) {
        held().retain(|g| g != &guard);
        return None;
    }
    let release = Release {
        mine: snapshot_lock(&guard).ok().flatten(),
        guard,
    };
    let value = f();
    drop(release);
    Some(value)
}

fn held() -> std::sync::MutexGuard<'static, Vec<PathBuf>> {
    HELD.lock().unwrap_or_else(|e| e.into_inner())
}

fn acquire(guard: &Path) -> bool {
    let body = std::process::id().to_string();
    for attempt in 0.. {
        match create_lock_file(guard, &body) {
            Ok(true) => return true,
            Ok(false) => {}
            Err(_) => return false,
        }
        if clear_dead_guard(guard) && create_lock_file(guard, &body).unwrap_or(false) {
            return true;
        }
        let Some(ms) = BUSY_RETRY_MS.get(attempt) else {
            return false;
        };
        std::thread::sleep(Duration::from_millis(*ms));
    }
    false
}

/// Clears a guard no live taker is inside; true when there is none now. This process's own pid in a guard it
/// does not hold is a leftover (an earlier process with this pid, or a release that failed).
fn clear_dead_guard(guard: &Path) -> bool {
    let Ok(mut file) = std::fs::File::open(guard) else {
        return !guard.exists();
    };
    let (Ok(meta), mut raw) = (file.metadata(), String::new()) else {
        return false;
    };
    if file.read_to_string(&mut raw).is_err() {
        return false;
    }
    let age = meta
        .modified()
        .ok()
        .and_then(|m| SystemTime::now().duration_since(m).ok());
    let old = age.is_some_and(|a| a > STALE_GUARD);
    let pid = raw.trim().parse::<u32>().ok();
    if !old
        && (pid.is_none() || pid.is_some_and(|p| p != std::process::id() && is_process_alive(p)))
    {
        return false;
    }
    let (dev, ino) = file_identity(&meta);
    let read = LockSnapshot { raw, dev, ino };
    match snapshot_lock(guard) {
        Ok(None) => true,
        Ok(Some(now)) if now == read => match std::fs::remove_file(guard) {
            Ok(()) => true,
            Err(e) => e.kind() == ErrorKind::NotFound,
        },
        _ => false,
    }
}

/// Removes the guard when the takeover ends, only while it is still the one this call created.
struct Release {
    guard: PathBuf,
    mine: Option<LockSnapshot>,
}

impl Drop for Release {
    fn drop(&mut self) {
        held().retain(|g| g != &self.guard);
        if let (Some(mine), Ok(Some(now))) = (&self.mine, snapshot_lock(&self.guard)) {
            if &now == mine {
                let _ = std::fs::remove_file(&self.guard);
            }
        }
    }
}
