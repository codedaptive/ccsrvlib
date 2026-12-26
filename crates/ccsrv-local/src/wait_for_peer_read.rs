//! `wait_for_peer_read`: waits until the peer has read what this end wrote.

use crate::LocalStream;
use std::time::Instant;

#[cfg(windows)]
pub fn wait_for_peer_read(stream: &LocalStream, deadline: Instant) -> bool {
    stream.wait_for_peer_read(deadline)
}

#[cfg(unix)]
pub fn wait_for_peer_read(_stream: &LocalStream, _deadline: Instant) -> bool {
    true
}
