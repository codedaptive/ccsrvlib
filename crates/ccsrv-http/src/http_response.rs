//! One HTTP/1.1 response, as the server writes it or the client reads it.

/// A response of the MCP streamable HTTP transport: its status, its header fields and its body. A response
/// the server writes carries no `Content-Length` field (`write_http_response` adds one from the body); one
/// `read_http_response` reads keeps every field as read, `Content-Length` included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}
