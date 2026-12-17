use ccsrv_process::{is_process_alive, process_start_time};
use ccsrv_testkit::dead_pid;

#[test]
fn a_reaped_child_and_pid_zero_cannot_own_a_lock() {
    assert!(is_process_alive(std::process::id()));
    assert!(!is_process_alive(0));
    assert!(!is_process_alive(dead_pid()));
}

#[test]
fn start_time_is_stable_when_available_and_absent_after_exit() {
    let pid = std::process::id();
    let started = process_start_time(pid);
    #[cfg(target_os = "linux")]
    assert!(started.is_some());
    #[cfg(windows)]
    assert!(started.is_none());
    assert_eq!(process_start_time(pid), started);
    assert_eq!(process_start_time(dead_pid()), None);
}
