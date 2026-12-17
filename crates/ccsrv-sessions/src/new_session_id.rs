//! A fresh `Mcp-Session-Id`.

use std::io::{self, Read};

/// 32 lowercase hex characters from 16 bytes of `/dev/urandom`: 128 random bits, so an id is not
/// practically guessable or repeatable, and only visible ASCII, as the transport requires of a session id.
pub fn new_session_id() -> io::Result<String> {
    let mut bytes = [0u8; 16];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}
