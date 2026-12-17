//! The machine server's recorded HTTP port.

use std::io;
use std::path::Path;

/// The port recorded in `file` (`<state>/http-port`): a decimal port, surrounding whitespace allowed; None
/// when the file does not exist (no port chosen yet). A record that cannot be read is that error; one that is
/// not a port number, or is 0, is `InvalidData`, since no server can be reached on it.
pub fn read_http_port(file: &Path) -> io::Result<Option<u16>> {
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    match text.trim().parse::<u16>() {
        Ok(port) if port != 0 => Ok(Some(port)),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} does not hold a port number: {:?}", file.display(), text.trim()),
        )),
    }
}
