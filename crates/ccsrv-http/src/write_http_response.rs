//! Writing one response on a server connection.

use super::push_header_lines::push_header_lines;
use super::HttpResponse;
use std::io::{self, Write};

/// Writes `response` to `writer` as HTTP/1.1, in one write so the head and body leave together: the status
/// line with its reason phrase, the response's header fields, `Content-Length` from the body (on every
/// response, so a client always knows where the response ends), a blank line and the body;
/// then flushes.
pub fn write_http_response(writer: &mut impl Write, response: &HttpResponse) -> io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {} {}\r\n",
        response.status,
        reason_phrase(response.status)
    );
    push_header_lines(&mut head, &response.headers);
    head.push_str(&format!("Content-Length: {}\r\n\r\n", response.body.len()));
    let mut bytes = head.into_bytes();
    bytes.extend_from_slice(&response.body);
    writer.write_all(&bytes)?;
    writer.flush()
}

/// The RFC 9110 reason phrase of each status the transport answers; empty for any other (a reason phrase is
/// optional on the wire).
fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        202 => "Accepted",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        411 => "Length Required",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        _ => "",
    }
}
