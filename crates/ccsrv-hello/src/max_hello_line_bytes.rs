//! The bound on a hello line.

/// Longest hello line either side reads, 64 KiB as in the fork: room for a deep launch directory (JSON escaping
/// can multiply it), the focus list and the allowlist, and a bound against a peer that never sends a newline.
pub const MAX_HELLO_LINE_BYTES: usize = 65536;
