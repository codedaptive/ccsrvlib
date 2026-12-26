use ccsrv_local::LocalStream;
use std::net::Shutdown;

pub(crate) fn close_gently(stream: &LocalStream) {
    let _ = stream.shutdown(Shutdown::Write);
    let _ = stream.shutdown(Shutdown::Read);
}
