//! Reading the optional client hello at the start of a connection.

use super::MAX_HELLO_LINE_BYTES;
use ccsrv_local::LocalStream;
use std::io::{BufRead, BufReader, Read};
use std::time::Duration;

/// Waits up to `timeout` for the first line and reads at most `MAX_HELLO_LINE_BYTES` of it. Returns the peers
/// when `parse` reads that line as a client hello; otherwise None and the bytes read, which the caller puts
/// back in front of the input (a client that sends no hello starts with its first message). Fail-safe on every
/// path: a timeout, an error, an over-long line or a line that is not a hello all serve the connection without
/// peers.
pub fn read_client_hello<P>(
    reader: &mut BufReader<LocalStream>,
    timeout: Duration,
    parse: &dyn Fn(&str) -> Option<P>,
) -> (Option<P>, Vec<u8>) {
    let _ = reader.get_ref().set_read_timeout(Some(timeout));
    let mut line = Vec::new();
    let limit = MAX_HELLO_LINE_BYTES as u64 + 1;
    let read = (&mut *reader).take(limit).read_until(b'\n', &mut line);
    let _ = reader.get_ref().set_read_timeout(None);
    if read.is_ok() && line.ends_with(b"\n") {
        if let Some(peers) = parse(&String::from_utf8_lossy(&line)) {
            return (Some(peers), Vec::new());
        }
    }
    (None, line)
}
