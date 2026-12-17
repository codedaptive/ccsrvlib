//! Whether an `Origin` value is a page served from this machine.

use super::is_local_host;

/// True when `origin` (an `Origin` header value) is `http://` or `https://` followed by a local host as
/// `is_local_host` reads it and nothing more; false for `null`, any other scheme or host, and anything after
/// the authority. The MCP streamable HTTP transport refuses a non-local origin, against DNS rebinding.
pub fn is_local_origin(origin: &str) -> bool {
    origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))
        .is_some_and(is_local_host)
}
