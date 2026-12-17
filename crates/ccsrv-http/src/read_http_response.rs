//! Reading one response on a client connection.

use super::read_http_message::read_http_message;
use super::{HttpReadError, HttpResponse};
use std::io::{self, BufRead};

/// The response on `reader`: status line `HTTP/1.x SP <3-digit status> [SP reason]`, header fields, and a body
/// by `Content-Length` (empty without one: the machine server always sends it), with the caps and refusals of
/// `read_http_message`. A connection that ends before any byte is `Io` (`UnexpectedEof`): the server closed it
/// without answering.
pub fn read_http_response(reader: &mut impl BufRead) -> Result<HttpResponse, HttpReadError> {
    let Some((start, headers, body)) = read_http_message(reader)? else {
        return Err(HttpReadError::Io(io::ErrorKind::UnexpectedEof.into()));
    };
    let mut parts = start.splitn(3, ' ');
    let (Some(version), Some(code)) = (parts.next(), parts.next()) else {
        return Err(HttpReadError::Malformed);
    };
    if !version.starts_with("HTTP/1.") || code.len() != 3 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return Err(HttpReadError::Malformed);
    }
    Ok(HttpResponse {
        status: code.parse().map_err(|_| HttpReadError::Malformed)?,
        headers,
        body,
    })
}
