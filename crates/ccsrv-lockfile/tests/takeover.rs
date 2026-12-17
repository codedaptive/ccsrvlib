use ccsrv_lockfile::{
    create_lock_file, remove_lock_if_unchanged, snapshot_lock, with_takeover_guard, LockRemoval,
};
use ccsrv_testkit::{dead_pid, TempDir};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, SystemTime};

#[test]
fn only_the_first_create_wins_and_leaves_the_whole_record_and_no_temp_file() {
    let tmp = TempDir::new("create-lock");
    let lock = tmp.join("writer.pid");
    assert!(create_lock_file(&lock, "first\n").unwrap());
    assert!(!create_lock_file(&lock, "second\n").unwrap());
    assert_eq!(std::fs::read_to_string(&lock).unwrap(), "first\n");
    #[cfg(unix)]
    assert_eq!(
        std::fs::metadata(&lock).unwrap().permissions().mode() & 0o777,
        0o600
    );
    #[cfg(windows)]
    {
        use ccsrv_owner_only::{current_user_sid, path_owner_and_dacl};
        let sid = current_user_sid().unwrap();
        let (owned, dacl) = path_owner_and_dacl(&lock);
        assert!(owned);
        assert!([format!("D:P(A;;GA;;;{sid})"), format!("D:P(A;;FA;;;{sid})")].contains(&dacl));
    }
    assert_eq!(std::fs::read_dir(&tmp.path).unwrap().count(), 1);
}

#[test]
fn removes_only_the_file_that_was_judged() {
    let tmp = TempDir::new("remove-unchanged");
    let lock = tmp.join("writer.pid");
    std::fs::write(&lock, "old").unwrap();
    let judged = snapshot_lock(&lock).unwrap().unwrap();

    // Other bytes now: someone else's lock.
    std::fs::write(&lock, "new").unwrap();
    assert_eq!(remove_lock_if_unchanged(&lock, &judged), LockRemoval::Changed);
    assert!(lock.exists());

    // The same bytes in a new file: a lock removed and re-created is a new lock.
    #[cfg(unix)]
    {
        let kept = tmp.join("kept");
        std::fs::rename(&lock, &kept).unwrap();
        std::fs::write(&lock, "old").unwrap();
        assert_eq!(remove_lock_if_unchanged(&lock, &judged), LockRemoval::Changed);
    }
    let judged = snapshot_lock(&lock).unwrap().unwrap();
    assert_eq!(remove_lock_if_unchanged(&lock, &judged), LockRemoval::Removed);
    assert!(!lock.exists());
    assert_eq!(remove_lock_if_unchanged(&lock, &judged), LockRemoval::Gone);
    // The guard is gone too.
    assert!(!tmp.join("writer.pid.takeover").exists());
}
#[test]
fn runs_inside_the_guard_and_removes_it_after() {
    let tmp = TempDir::new("guard");
    let lock = tmp.join("server.pid");
    let guard = tmp.join("server.pid.takeover");
    let seen = with_takeover_guard(&lock, || {
        let body = std::fs::read_to_string(&guard).unwrap();
        // A nested takeover of the same lock by this process is busy, not a stale guard of its own pid.
        let nested = with_takeover_guard(&lock, || ());
        (body, nested)
    });
    assert_eq!(seen, Some((std::process::id().to_string(), None)));
    assert!(!guard.exists());
}

#[test]
fn a_guard_left_by_a_dead_taker_is_cleared() {
    let tmp = TempDir::new("guard-dead");
    let lock = tmp.join("server.pid");
    std::fs::write(tmp.join("server.pid.takeover"), dead_pid().to_string()).unwrap();
    assert_eq!(with_takeover_guard(&lock, || 7), Some(7));
}

#[test]
fn an_incomplete_guard_blocks_takeover_until_it_is_stale() {
    let tmp = TempDir::new("guard");
    let lock = tmp.join("server.pid");
    let guard = tmp.join("server.pid.takeover");
    std::fs::write(&guard, "").unwrap();
    assert_eq!(with_takeover_guard(&lock, || ()), None);
    let file = std::fs::File::options().write(true).open(&guard).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(60))
        .unwrap();
    drop(file);
    assert_eq!(with_takeover_guard(&lock, || ()), Some(()));
    assert!(!guard.exists());
}
