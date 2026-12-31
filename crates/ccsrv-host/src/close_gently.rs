use ccsrv_local::LocalStream;
use std::net::Shutdown;
use std::time::Instant;

pub(crate) fn close_gently(stream: &LocalStream, force_by: Option<Instant>) {
    let _ = stream.shutdown(Shutdown::Write);
    if let Some(deadline) = force_by {
        let _ = ccsrv_local::wait_for_peer_read(stream, deadline);
        let _ = stream.shutdown(Shutdown::Both);
    } else {
        let _ = stream.shutdown(Shutdown::Read);
    }
}
