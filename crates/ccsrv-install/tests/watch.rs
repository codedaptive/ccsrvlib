use ccsrv_install::{client_sweep_interval, install_changed_reason, install_check_interval, InstallStamp};
use ccsrv_testkit::TempDir;
use std::time::Duration;

#[test]
fn only_a_change_or_removal_is_reported() {
    let tmp = TempDir::new("watch");
    let exe = tmp.join("tool");
    std::fs::write(&exe, b"old").unwrap();
    let stamp = InstallStamp::read(&exe).unwrap();
    let reason = || install_changed_reason(&exe, &stamp, "1.2.3");
    assert_eq!(reason(), None);
    std::fs::write(&exe, b"new binary").unwrap();
    assert_eq!(
        reason().as_deref(),
        Some("Install replaced (this daemon is v1.2.3)")
    );
    std::fs::remove_file(&exe).unwrap();
    assert_eq!(
        reason(),
        Some(format!("Install removed ({} is gone)", exe.display()))
    );
}

#[cfg(unix)]
#[test]
fn a_rename_is_seen_even_when_size_and_modification_time_match() {
    let tmp = TempDir::new("replace");
    let exe = tmp.join("tool");
    let replacement = tmp.join("new");
    std::fs::write(&exe, b"old").unwrap();
    let stamp = InstallStamp::read(&exe).unwrap();
    std::fs::write(&replacement, b"new").unwrap();
    std::fs::File::open(&replacement)
        .unwrap()
        .set_modified(exe.metadata().unwrap().modified().unwrap())
        .unwrap();
    std::fs::rename(replacement, &exe).unwrap();
    assert!(install_changed_reason(&exe, &stamp, "1").is_some());
}

#[cfg(unix)]
#[test]
fn a_symlink_loop_does_not_prove_removal() {
    let tmp = TempDir::new("loop");
    let stamp = InstallStamp::read(&tmp.path).unwrap();
    let link = tmp.join("loop");
    std::os::unix::fs::symlink(&link, &link).unwrap();
    assert_eq!(install_changed_reason(&link, &stamp, "1"), None);
}

#[test]
fn zero_disables_the_timers_and_bad_sweep_intervals_use_the_default() {
    assert_eq!(install_check_interval(Some("0")), None);
    assert_eq!(client_sweep_interval(Some("0")), None);
    assert_eq!(
        client_sweep_interval(Some("12.9")),
        Some(Duration::from_millis(12))
    );
    for raw in ["", "-1", "later", "NaN"] {
        assert_eq!(client_sweep_interval(Some(raw)), Some(Duration::from_secs(30)));
    }
}
