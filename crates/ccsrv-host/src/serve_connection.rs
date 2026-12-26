use super::{close_gently, read_client_hello, ConnectionHandler};
use ccsrv_local::LocalStream;
use std::io::{BufRead, BufReader, Cursor, Read, Write};
use std::time::Duration;

const CLIENT_HELLO_TIMEOUT: Duration = Duration::from_secs(3);

pub fn serve_connection<H: ConnectionHandler>(
    stream: LocalStream,
    handler: &H,
    hello_line: &str,
    on_peers: &dyn Fn(Option<&H::Peers>),
    late: bool,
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
    let mut input: Box<dyn BufRead + Send> = Box::new(BufReader::new(Cursor::new(put_back).chain(reader)));
    if late {
        let mut request = Vec::new();
        input.read_until(b'\n', &mut request)?;
        input = Box::new(BufReader::new(Cursor::new(request)));
    }
    let served = handler.serve(peers.as_ref(), heard, input, writer);
    close_gently(&closer, None);
    served
}
