//! One HTTP/1.1 request, as the server reads it or the client sends it.

/// A request of the MCP streamable HTTP transport: its method, its path (the request target without any
/// `?query`), its header fields in the order they came, and its body (by `Content-Length` only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}
