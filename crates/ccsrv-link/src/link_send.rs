//! Writing one client line to the attached server.

use super::{LinkState, LinkStatus};
use serde_json::Value;

/// Queues `line` for the server `state` is attached to (its writer thread writes it), remembering a request
/// other than `initialize` until its answer comes back (`inflight`), so it is answered with the error if the
/// server goes away first. A write that fails is left to the server reader, which sees the same broken
/// connection. Nothing is sent unless the link is `Ready`.
pub(super) fn link_send(state: &mut LinkState, line: String) {
    if let Ok(message) = serde_json::from_str::<Value>(&line) {
        let is_request = message
            .get("method")
            .and_then(Value::as_str)
            .is_some_and(|m| m != "initialize");
        if let (true, Some(id)) = (is_request, message.get("id")) {
            state.inflight.push((id.clone(), line.clone()));
        }
    }
    if let LinkStatus::Ready(_, to_server) = &state.status {
        let _ = to_server.send(line);
    }
}
