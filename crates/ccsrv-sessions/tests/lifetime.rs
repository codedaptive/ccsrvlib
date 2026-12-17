use ccsrv_sessions::HttpSessions;
use std::time::{Duration, Instant};

#[test]
fn use_refreshes_the_idle_deadline_and_delete_leaves_a_running_request_alive() {
    let sessions = HttpSessions::default();
    let now = Instant::now();
    let hour = Duration::from_secs(3600);
    let first = sessions.open("active", now).unwrap();
    let idle = sessions.open("idle", now).unwrap();
    assert_ne!(first, idle);
    assert_eq!(first.len(), 32);
    assert!(first
        .bytes()
        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    let running = sessions.find(&first, now + 23 * hour).unwrap();
    assert!(sessions.find(&idle, now + 24 * hour).is_none());
    assert!(sessions.end(&first, now + 24 * hour));
    assert!(!sessions.end(&first, now + 24 * hour));
    assert_eq!(*running, "active");
}

#[test]
fn capacity_evicts_the_least_recently_used_session() {
    let sessions = HttpSessions::default();
    let now = Instant::now();
    let later = |n| now + Duration::from_millis(n);
    let first = sessions.open(0, now).unwrap();
    let second = sessions.open(1, later(1)).unwrap();
    for i in 2..1024 {
        sessions.open(i, later(i)).unwrap();
    }
    assert!(sessions.find(&first, later(1024)).is_some());
    sessions.open(1024, later(1025)).unwrap();
    assert!(sessions.find(&second, later(1026)).is_none());
    assert!(sessions.find(&first, later(1026)).is_some());
}
