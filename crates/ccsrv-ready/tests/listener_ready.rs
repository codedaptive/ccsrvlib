#![cfg(unix)]
use ccsrv_ready::listener_ready;
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn a_readable_descriptor_is_ready_unless_shutdown_has_begun() {
    let (reader, mut writer) = UnixStream::pair().unwrap();
    let stopping = AtomicBool::new(false);
    assert!(!listener_ready(&reader, &stopping));
    writer.write_all(b"x").unwrap();
    assert!(listener_ready(&reader, &stopping));
    stopping.store(true, Ordering::SeqCst);
    assert!(!listener_ready(&reader, &stopping));
}
