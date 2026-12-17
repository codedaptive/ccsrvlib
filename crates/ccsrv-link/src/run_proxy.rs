//! The proxy's client loop.

use super::{keep_link, DaemonRetry, ProxyLink};
use ccsrv_local::LocalStream;
use serde_json::{json, Value};
use std::io::BufRead;
use std::sync::Arc;

/// Methods the proxy answers itself, as the fork's local handshake: the listings depend only on
/// this process (its registry and `CCTING_MCP_TOOLS`, which is also what the server's session
/// got in the hello), so the client's tools register at once instead of after the server has been
/// found or started; `ping` is answered at once too, so a client's ping never waits on a server
/// being found (server spec rule 41).
const LOCAL: [&str; 5] = [
    "ping",
    "tools/list",
    "resources/list",
    "resources/templates/list",
    "prompts/list",
];

/// Runs the proxy for the client on `input` until it closes: `connect` (finding or starting the
/// server, or saying why it could not) runs on a thread of its own, so the handshake never waits
/// for it, and attaches the link or fails it with that reason, then tries again with `retry`'s
/// backoff while no server serves the session (`keep_link`). Each client line: `initialize` is
/// answered from the local session (the same payload the server sends) and also forwarded, to give
/// the server's session the client's info; `ping` and the listings are answered locally;
/// `server/discover` (probed by some clients before `initialize`) gets method-not-found; everything
/// else goes to `ProxyLink::route`. At the end of `input` the server connection is closed. Returns
/// the first read error.
pub fn run_proxy(
    link: Arc<ProxyLink>,
    connect: impl Fn() -> Result<LocalStream, String> + Send + 'static,
    retry: Option<DaemonRetry>,
    mut input: impl BufRead,
) -> std::io::Result<()> {
    let connecting = link.clone();
    std::thread::spawn(move || keep_link(&connecting, &connect, retry, &std::thread::sleep));
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        if input.read_until(b'\n', &mut bytes)? == 0 {
            link.close();
            return Ok(());
        }
        let line = String::from_utf8_lossy(&bytes).trim().to_string();
        if line.is_empty() {
            continue;
        }
        let message: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        let method = message.get("method").and_then(Value::as_str).unwrap_or("");
        let id = message.get("id").cloned();
        if method == "initialize" {
            let mut state = link.state.lock().unwrap_or_else(|e| e.into_inner());
            state.init_id = id;
            state.init_line = Some(line.clone());
            drop(state);
            if let Some(reply) = link.local.handle_line(&line) {
                link.write_line(&reply);
            }
            link.route(line);
        } else if LOCAL.contains(&method) {
            if let Some(reply) = link.local.handle_line(&line) {
                link.write_line(&reply);
            }
        } else if let (true, Some(id)) = (method == "server/discover", id) {
            let error = json!({"code": -32601, "message": "Method not found: server/discover"});
            link.write_line(&json!({"jsonrpc": "2.0", "id": id, "error": error}).to_string());
        } else {
            link.route(line);
        }
    }
}
