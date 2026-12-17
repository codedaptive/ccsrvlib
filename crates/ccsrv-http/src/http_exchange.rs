//! One request to the machine server's HTTP transport, from a client.

use super::push_header_lines::push_header_lines;
use super::{read_http_response, HttpReadError, HttpRequest, HttpResponse};
use std::io::{self, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

/// Sends `request` to the machine server on 127.0.0.1:`port` and reads its one response, on a connection of
/// its own. It always connects to 127.0.0.1, whatever local host a caller's URL names (`localhost`):
/// the server binds only 127.0.0.1, so that is where any local URL for it must arrive; the caller checks its
/// URL is local before calling. With `timeout`, the connect, every read and every write are bounded by it;
/// without, none is, since a tool call may run long. The request goes out with `Host: 127.0.0.1:<port>`,
/// `Content-Length` and `Connection: close` added after its own header fields, which must not repeat them.
/// A response that is not valid HTTP is an `InvalidData` error.
pub fn http_exchange(
    port: u16,
    request: &HttpRequest,
    timeout: Option<Duration>,
) -> io::Result<HttpResponse> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = match timeout {
        Some(limit) => TcpStream::connect_timeout(&address, limit)?,
        None => TcpStream::connect(address)?,
    };
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)?;
    let mut head = format!("{} {} HTTP/1.1\r\n", request.method, request.path);
    push_header_lines(&mut head, &request.headers);
    head.push_str(&format!(
        "Host: 127.0.0.1:{port}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        request.body.len()
    ));
    let mut bytes = head.into_bytes();
    bytes.extend_from_slice(&request.body);
    stream.write_all(&bytes)?;
    stream.flush()?;
    read_http_response(&mut BufReader::new(stream)).map_err(|error| match error {
        HttpReadError::Io(error) => error,
        other => io::Error::new(
            io::ErrorKind::InvalidData,
            format!("the Ting server's reply is not a valid HTTP response ({other:?})"),
        ),
    })
}
