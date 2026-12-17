//! Serving one local connection.

use super::{read_client_hello, ConnectionHandler};
use ccsrv_local::LocalStream;
use std::io::{BufReader, Cursor, Read, Write};
use std::net::Shutdown;
use std::time::Duration;

/// How long the server waits for a client hello before serving without one.
const CLIENT_HELLO_TIMEOUT: Duration = Duration::from_secs(3);

/// Writes `hello_line`, reads the optional client hello (`read_client_hello`), reports the peers to
/// `on_peers`, and hands the connection to `handler`. Shuts the connection down when the handler returns.
pub fn serve_connection<H: ConnectionHandler>(
    stream: LocalStream,
    handler: &H,
    hello_line: &str,
    on_peers: &dyn Fn(Option<&H::Peers>),
) -> std::io::Result<()> {
    let mut writer = stream.try_clone()?;
    writer.write_all(hello_line.as_bytes())?;
    writer.write_all(b"\n")?;
    writer.flush()?;
    let closer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    let (peers, put_back) = read_client_hello(&mut reader, CLIENT_HELLO_TIMEOUT, &|line| handler.parse_hello(line));
    let heard = peers.is_some() || !put_back.is_empty();
    on_peers(peers.as_ref());
    let input = Box::new(BufReader::new(Cursor::new(put_back).chain(reader)));
    let served = handler.serve(peers.as_ref(), heard, input, writer);
    let _ = closer.shutdown(Shutdown::Both);
    served
}
