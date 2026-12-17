//! Who serves the machine server's HTTP port.

use super::{find_header, http_exchange, HttpProbe, HttpRequest};
use ccsrv_identity::ToolId;
use std::time::Duration;

/// Bounds the probe: a Ting server answers `GET /mcp` without running any tool, so a reply slower than
/// this comes from something else, and `<program> daemon` must not hang on a program that accepts and never
/// answers.
const PROBE_TIMEOUT: Duration = Duration::from_secs(2);

/// Asks 127.0.0.1:`port` who it is with a `GET /mcp`, which a Ting server answers (405) with its pid in
/// `<Name>-Server-Pid`: `Serves` with that pid; `Other` when the connection is accepted but the reply is
/// missing, slower than `PROBE_TIMEOUT`, not HTTP, or names no pid; `Nothing` when the
/// connection is refused or its address unavailable.
pub fn probe_http_server(tool: &ToolId, port: u16) -> HttpProbe {
    match http_exchange(
        port,
        &HttpRequest {
            method: "GET".to_string(),
            path: "/mcp".to_string(),
            headers: Vec::new(),
            body: Vec::new(),
        },
        Some(PROBE_TIMEOUT),
    ) {
        Ok(response) => find_header(&response.headers, &tool.header("Server-Pid"))
            .and_then(|pid| pid.trim().parse().ok())
            .map_or(HttpProbe::Other, |pid| HttpProbe::Serves { pid }),
        Err(e) if is_unreachable(&e) => HttpProbe::Nothing,
        Err(_) => HttpProbe::Other,
    }
}

/// Whether the connect itself failed, as opposed to what came back over an accepted connection.
fn is_unreachable(error: &std::io::Error) -> bool {
    matches!(
        error.kind(),
        std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::AddrNotAvailable
    )
}
