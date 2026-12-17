//! Reading one request on a server connection.

use super::read_http_message::read_http_message;
use super::{HttpReadError, HttpRequest};
use std::io::BufRead;

/// The next request on `reader`, or None when the client closed the connection before sending a byte of
/// one (the end of a keep-alive connection). The request line is `METHOD SP target SP HTTP/1.x`; the
/// request's path is the target without its `?query`. A `POST` must carry `Content-Length` (411 otherwise);
/// `read_http_message` sets the caps and refuses `Transfer-Encoding`.
pub fn read_http_request(reader: &mut impl BufRead) -> Result<Option<HttpRequest>, HttpReadError> {
    let Some((start, headers, body)) = read_http_message(reader)? else {
        return Ok(None);
    };
    let mut parts = start.split(' ');
    let (Some(method), Some(target), Some(version), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(HttpReadError::Malformed);
    };
    if method.is_empty() || target.is_empty() || !version.starts_with("HTTP/1.") {
        return Err(HttpReadError::Malformed);
    }
    if method == "POST" && !headers.iter().any(|(name, _)| name.eq_ignore_ascii_case("Content-Length")) {
        return Err(HttpReadError::LengthRequired);
    }
    Ok(Some(HttpRequest {
        method: method.to_string(),
        path: target.split_once('?').map_or(target, |(path, _)| path).to_string(),
        headers,
        body,
    }))
}
