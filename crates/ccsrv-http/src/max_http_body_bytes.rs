//! The largest HTTP body the transport reads.

/// 8 MiB. A body is one JSON-RPC message, and the largest a client sends (a `tools/call` with its arguments)
/// is far below this; the cap bounds the memory one connection can make the server hold, since the body is
/// read whole before it is answered.
pub const MAX_HTTP_BODY_BYTES: usize = 8 * 1024 * 1024;
