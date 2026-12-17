//! MCP over streamable HTTP on 127.0.0.1 for a tool's server: the listener on the port recorded in the state
//! dir, started and stopped with the server, HTTP/1.1 read and written with std alone, `POST /mcp` answered by
//! the tool's session (`HttpApp`, `LineHandler`), and the client side a relay or a `daemon` command uses.
//! Infrastructure only: what a session answers is the tool's.

pub use ccsrv_http::*;
pub use ccsrv_http_server::*;
pub use ccsrv_sessions::*;
