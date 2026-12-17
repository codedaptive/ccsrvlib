//! `ProxyLink::serve_offline`: one client line with no server.

use super::ProxyLink;
use serde_json::{json, Value};

impl ProxyLink {
    /// Answers `line` while no server serves the session, opening no index and running no tool:
    /// `initialize` gets nothing (the client already has the proxy's reply), and every other
    /// request, `tools/call` included, an internal error whose message is the newest reason no
    /// server serves the session (the link's `why`, read when the line is answered), so the client
    /// never waits for a reply that will not come and is told why. Notifications and unparsable
    /// lines get nothing. `ping` never comes here: `run_proxy` answers it locally.
    pub(super) fn serve_offline(&self, line: &str) {
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            return;
        };
        let Some(id) = message.get("id").cloned() else {
            return;
        };
        let reply = match message.get("method").and_then(Value::as_str) {
            Some("initialize") | None => return,
            Some(_) => {
                let why = self
                    .state
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .why
                    .clone();
                json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32603, "message": why}})
            }
        };
        self.write_line(&reply.to_string());
    }
}
