use ccsrv_server_lock::*;
use ccsrv_testkit::{dead_pid, TempDir};
use std::sync::{Arc, Barrier};

fn sample() -> ServerLock {
    ServerLock {
        pid: 42,
        version: "0.1.0".into(),
        socket_path: "/s/server.sock".into(),
        started_at: 1_700_000_000_000,
        state_dir: "/s".into(),
        state_id: "1:2".into(),
    }
}

#[test]
fn racing_takers_elect_exactly_one() {
    let tmp = TempDir::new("acquire-race");
    let pid_file = Arc::new(tmp.join("server.pid"));
    let barrier = Arc::new(Barrier::new(8));
    let takers: Vec<_> = (0..8u32)
        .map(|i| {
            let (pid_file, barrier) = (pid_file.clone(), barrier.clone());
            std::thread::spawn(move || {
                let mut lock = sample();
                lock.pid = 100 + i;
                barrier.wait();
                acquire_server_lock(&pid_file, &lock).unwrap()
            })
        })
        .collect();
    let won = takers
        .into_iter()
        .map(|t| t.join().unwrap())
        .filter(|r| *r == LockAcquire::Acquired)
        .count();
    assert_eq!(won, 1);
    let wire = std::fs::read_to_string(&*pid_file).unwrap();
    let record = ServerLock::decode(&wire).unwrap();
    let value: serde_json::Value = serde_json::from_str(&wire).unwrap();
    assert_eq!(value["socketPath"], record.socket_path);
    assert_eq!(value["startedAt"], record.started_at);
    assert_eq!(value["stateId"], record.state_id);
}

#[test]
fn replaces_the_record_it_wrote_and_refuses_one_another_process_wrote() {
    let tmp = TempDir::new("refresh");
    let pid_file = tmp.join("server.pid");
    let initial = sample().encode();
    std::fs::write(&pid_file, &initial).unwrap();
    let mut bound = sample();
    bound.socket_path = "/tmp/fallback.sock".into();
    refresh_server_lock(&pid_file, &initial, &bound).unwrap();
    assert_eq!(
        ServerLock::decode(&std::fs::read_to_string(&pid_file).unwrap()),
        Some(bound.clone())
    );
    assert!(refresh_server_lock(&pid_file, &initial, &sample()).is_err());
    assert_eq!(
        ServerLock::decode(&std::fs::read_to_string(&pid_file).unwrap()),
        Some(bound)
    );
    assert_eq!(std::fs::read_dir(&tmp.path).unwrap().count(), 1);
}
#[test]
fn removes_only_a_lock_naming_the_pid() {
    let tmp = TempDir::new("remove-lock");
    let pid_file = tmp.join("server.pid");
    std::fs::write(&pid_file, sample().encode()).unwrap();
    remove_own_server_lock(&pid_file, 7);
    assert!(pid_file.exists());
    remove_own_server_lock(&pid_file, 42);
    assert!(!pid_file.exists());
    remove_own_server_lock(&pid_file, 42);
}

fn lock_of(pid: u32) -> ServerLock {
    ServerLock { pid, ..sample() }
}

#[test]
fn clears_a_dead_holders_lock_only_while_it_holds_the_judged_text() {
    let tmp = TempDir::new("clear-stale");
    let pid_file = tmp.join("server.pid");
    let dead = lock_of(dead_pid()).encode();
    std::fs::write(&pid_file, &dead).unwrap();
    assert!(!clear_stale_server_lock(&pid_file, "other text", false));
    assert!(pid_file.exists());
    assert!(clear_stale_server_lock(&pid_file, &dead, false));
    assert!(!pid_file.exists());
    // Already gone counts as cleared.
    assert!(clear_stale_server_lock(&pid_file, &dead, false));
}

#[test]
fn a_live_holder_is_kept_unless_its_identity_was_disproved() {
    let tmp = TempDir::new("clear-live");
    let pid_file = tmp.join("server.pid");
    let live = lock_of(std::process::id()).encode();
    std::fs::write(&pid_file, &live).unwrap();
    assert!(!clear_stale_server_lock(&pid_file, &live, false));
    assert!(pid_file.exists());
    assert!(clear_stale_server_lock(&pid_file, &live, true));
    assert!(!pid_file.exists());
}

#[test]
fn a_partial_record_is_taken_until_explicitly_cleared() {
    let tmp = TempDir::new("partial");
    let file = tmp.join("server.pid");
    for raw in [
        "{",
        r#"{"pid":42}"#,
        &ServerLock {
            state_id: String::new(),
            ..sample()
        }
        .encode(),
    ] {
        std::fs::write(&file, raw).unwrap();
        assert_eq!(
            acquire_server_lock(&file, &sample()).unwrap(),
            LockAcquire::Taken {
                existing: None,
                contents: Some(raw.into())
            }
        );
        assert!(clear_stale_server_lock(&file, raw, false));
    }
}
