#![cfg(unix)]
use ccsrv_local::{local_endpoint, LocalStream};

#[test]
fn an_unnamed_peer_has_no_filesystem_endpoint() {
    let (stream, _peer) = LocalStream::pair().unwrap();
    assert_eq!(local_endpoint(&stream), None);
}
