use ccsrv_supervise::{
    arm_startup_alarm, liveness_timeout, spawn_liveness_watchdog, startup_handshake_timeout,
};
use std::io::{BufRead, BufReader, Cursor};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[test]
fn a_session_that_never_hears_a_byte_is_abandoned() {
    let (fired, heard) = channel();
    let (reader, _writer) = std::io::pipe().unwrap();
    let _input = arm_startup_alarm(
        BufReader::new(reader),
        Some(Duration::from_millis(30)),
        move || {
            fired.send(()).unwrap();
        },
    );
    assert!(heard.recv_timeout(Duration::from_secs(5)).is_ok());
}

#[test]
fn the_first_byte_disarms_it_for_good() {
    let (fired, heard) = channel();
    let mut input = arm_startup_alarm(Cursor::new("{}\n"), Some(Duration::from_millis(100)), move || {
        let _ = fired.send(());
    });
    let mut line = String::new();
    input.read_line(&mut line).unwrap();
    assert_eq!(
        heard.recv_timeout(Duration::from_secs(5)),
        Err(RecvTimeoutError::Disconnected)
    );
}

#[test]
fn a_heartbeat_stuck_on_the_shared_state_is_reported_once() {
    let shared = Arc::new(Mutex::new(()));
    let held = shared.lock().unwrap();
    let (fired, heard) = channel();
    let timeout = Duration::from_millis(100);
    let beat = {
        let shared = shared.clone();
        move || drop(shared.lock())
    };
    spawn_liveness_watchdog(timeout, beat, move |stalled| {
        fired.send(stalled).unwrap();
    });
    let stalled = heard.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(stalled > timeout, "{stalled:?}");
    // on_wedged is FnOnce and the watcher returns, dropping the sender.
    assert_eq!(heard.recv(), Err(std::sync::mpsc::RecvError));
    drop(held);
}

#[test]
fn the_two_backstops_have_different_opt_out_rules() {
    assert_eq!(startup_handshake_timeout(Some("0")), None);
    assert_eq!(
        startup_handshake_timeout(Some("1500.7")),
        Some(Duration::from_millis(1500))
    );
    assert_eq!(liveness_timeout(None, Some("0")), Some(Duration::from_secs(60)));
    assert_eq!(liveness_timeout(Some(" YES "), Some("500")), None);
}
