//! The machine server's HTTP port, recorded once (spec item 20).

use super::read_http_port;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static WRITERS: AtomicU64 = AtomicU64::new(0);

/// The port recorded in `file` (`<state>/http-port`), recording `port` first when there is none; it binds
/// nothing. The record is written whole to a temp file beside `file` and hard-linked to it, so a reader never
/// sees a partial record and an existing record is never replaced; when another writer's record appeared
/// first, its port is returned. A record that is not a port is the error `read_http_port` gives. The temp
/// file is removed in every case.
pub fn record_http_port(file: &Path, port: u16) -> io::Result<u16> {
    if let Some(recorded) = read_http_port(file)? {
        return Ok(recorded);
    }
    // Unique per writer, so one writer never removes another's temp file before it is linked.
    let temp = file.with_file_name(format!(
        ".http-port.{}.{}.tmp",
        std::process::id(),
        WRITERS.fetch_add(1, Ordering::Relaxed)
    ));
    let linked = std::fs::write(&temp, format!("{port}\n")).and_then(|()| std::fs::hard_link(&temp, file));
    let _ = std::fs::remove_file(&temp);
    match linked {
        Ok(()) => Ok(port),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => read_http_port(file)?.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("{} vanished after another writer made it", file.display()),
            )
        }),
        Err(e) => Err(e),
    }
}
