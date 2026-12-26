//! Tests of `wait_for_peer_read`.

#[cfg(unix)]
#[test]
fn unread_bytes_never_hold_a_socket() {
    use crate::wait_for_peer_read;
    use std::io::Write;
    use std::os::unix::net::UnixStream;
    use std::time::Instant;

    let (mut a, _b) = UnixStream::pair().unwrap();
    a.write_all(b"never read").unwrap();
    assert!(wait_for_peer_read(&a, Instant::now()));
}
