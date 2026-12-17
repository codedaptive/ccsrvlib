use ccsrv_parent::supervision_lost_reason;

#[test]
fn a_changed_parent_is_lost_and_a_live_parent_and_host_are_not() {
    let alive = |_: u32| true;
    assert_eq!(supervision_lost_reason(10, 10, Some(20), &alive), None);
    assert_eq!(
        supervision_lost_reason(10, 1, Some(20), &alive).as_deref(),
        Some("ppid 10 -> 1")
    );
}

#[cfg(unix)]
#[test]
fn on_unix_a_dead_host_is_lost_and_a_dead_unchanged_parent_is_not() {
    let dead = |_: u32| false;
    assert_eq!(supervision_lost_reason(10, 10, None, &dead), None);
    assert_eq!(
        supervision_lost_reason(10, 10, Some(20), &dead).as_deref(),
        Some("host pid 20 exited")
    );
}

#[cfg(windows)]
#[test]
fn on_windows_a_dead_original_parent_or_host_is_lost_and_pid_1_is_skipped() {
    let alive = |_: u32| true;
    let dead = |_: u32| false;
    let host_dead = |pid: u32| pid != 20;
    assert_eq!(
        supervision_lost_reason(5, 5, None, &dead).as_deref(),
        Some("parent pid 5 exited")
    );
    assert_eq!(supervision_lost_reason(1, 1, None, &dead), None);
    assert_eq!(supervision_lost_reason(5, 5, Some(20), &alive), None);
    assert_eq!(
        supervision_lost_reason(5, 5, Some(20), &host_dead).as_deref(),
        Some("host pid 20 exited")
    );
}

#[test]
fn init_is_not_a_host_and_zero_disables_polling() {
    use ccsrv_parent::{parse_host_ppid, ppid_poll};
    for raw in ["0", "1", "-3", "1.5"] {
        assert_eq!(parse_host_ppid(Some(raw)), None);
    }
    assert_eq!(parse_host_ppid(Some(" 42 ")), Some(42));
    assert_eq!(ppid_poll(Some("0")), None);
    assert_eq!(ppid_poll(Some("-1")), ppid_poll(None));
}
