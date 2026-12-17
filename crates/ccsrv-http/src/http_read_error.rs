//! Why an HTTP/1.1 message could not be read.

use std::io;

/// Why `read_http_request` or `read_http_response` read no message. Each variant but `Io` names the status
/// the server answers before it closes the connection; after `Io` the connection is unusable and nothing is
/// written.
#[derive(Debug)]
pub enum HttpReadError {
    /// Not an HTTP/1.x message: a bad start line or header field, conflicting or non-numeric
    /// `Content-Length`s, invalid UTF-8 in the head, or a message that ends early. 400 Bad Request.
    Malformed,
    /// The body is over `MAX_HTTP_BODY_BYTES`, or the head over its byte or field-count cap. 413.
    TooLarge,
    /// A `POST` with no `Content-Length`. 411 Length Required.
    LengthRequired,
    /// Any `Transfer-Encoding`: bodies are read by `Content-Length` only. 501 Not Implemented.
    UnsupportedTransferEncoding,
    /// Reading failed on the connection, or it closed before a response began.
    Io(io::Error),
}
