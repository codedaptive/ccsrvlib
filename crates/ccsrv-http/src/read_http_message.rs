//! The part every HTTP/1.1 message the transport reads shares: start line, header fields, body.

use super::{HttpReadError, MAX_HTTP_BODY_BYTES};
use std::io::{BufRead, ErrorKind, Read};

/// Bytes the start line and header section may take together: far more than any client's head, little
/// enough that a connection cannot make the server hold memory by never ending its head.
const MAX_HEAD_BYTES: usize = 64 * 1024;

/// Header fields one message may carry, a second bound on the head beside its bytes.
const MAX_HEADER_FIELDS: usize = 100;

/// The start line, header fields (name, value with surrounding blanks trimmed) and body of the next message
/// on `reader`, or None when it ends cleanly before the first byte (a keep-alive client closing). The body is
/// read by `Content-Length` only, empty without one; any `Transfer-Encoding` is refused before a body is read,
/// as is a `Content-Length` over `MAX_HTTP_BODY_BYTES`. Lines end in CRLF or a bare LF.
pub(super) fn read_http_message(
    reader: &mut impl BufRead,
) -> Result<Option<(String, Vec<(String, String)>, Vec<u8>)>, HttpReadError> {
    let mut budget = MAX_HEAD_BYTES;
    let Some(start) = read_head_line(reader, &mut budget)? else {
        return Ok(None);
    };
    let mut headers = Vec::new();
    loop {
        let line = read_head_line(reader, &mut budget)?.ok_or(HttpReadError::Malformed)?;
        if line.is_empty() {
            break;
        }
        if headers.len() == MAX_HEADER_FIELDS {
            return Err(HttpReadError::TooLarge);
        }
        headers.push(parse_header(&line)?);
    }
    if headers.iter().any(|(name, _)| name.eq_ignore_ascii_case("Transfer-Encoding")) {
        return Err(HttpReadError::UnsupportedTransferEncoding);
    }
    let length = content_length(&headers)?;
    if length > MAX_HTTP_BODY_BYTES {
        return Err(HttpReadError::TooLarge);
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).map_err(|e| match e.kind() {
        ErrorKind::UnexpectedEof => HttpReadError::Malformed,
        _ => HttpReadError::Io(e),
    })?;
    Ok(Some((start, headers, body)))
}

/// One head line without its line ending, charged to `budget`; None at end of input before any byte.
fn read_head_line(
    reader: &mut impl BufRead,
    budget: &mut usize,
) -> Result<Option<String>, HttpReadError> {
    let mut line = Vec::new();
    let read = (&mut *reader)
        .take(*budget as u64 + 1)
        .read_until(b'\n', &mut line)
        .map_err(HttpReadError::Io)?;
    if read == 0 {
        return Ok(None);
    }
    if read > *budget {
        return Err(HttpReadError::TooLarge);
    }
    if line.pop() != Some(b'\n') {
        return Err(HttpReadError::Malformed);
    }
    *budget -= read;
    if line.last() == Some(&b'\r') {
        line.pop();
    }
    String::from_utf8(line).map(Some).map_err(|_| HttpReadError::Malformed)
}

/// A `name: value` field. A name with blanks in it, or a line starting with one (an obsolete folded
/// continuation), is malformed.
fn parse_header(line: &str) -> Result<(String, String), HttpReadError> {
    let (name, value) = line.split_once(':').ok_or(HttpReadError::Malformed)?;
    if name.is_empty() || name.contains(|c: char| c.is_ascii_whitespace()) {
        return Err(HttpReadError::Malformed);
    }
    Ok((name.to_string(), value.trim_matches([' ', '\t']).to_string()))
}

/// The body length the `Content-Length` fields give, 0 without one. Several fields must agree: two lengths
/// would let two readers split the stream differently. A length too large for `usize` is too large.
fn content_length(headers: &[(String, String)]) -> Result<usize, HttpReadError> {
    let mut length = None;
    for (_, value) in headers.iter().filter(|(name, _)| name.eq_ignore_ascii_case("Content-Length")) {
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
            return Err(HttpReadError::Malformed);
        }
        let parsed: usize = value.parse().map_err(|_| HttpReadError::TooLarge)?;
        if length.is_some_and(|known| known != parsed) {
            return Err(HttpReadError::Malformed);
        }
        length = Some(parsed);
    }
    Ok(length.unwrap_or(0))
}
