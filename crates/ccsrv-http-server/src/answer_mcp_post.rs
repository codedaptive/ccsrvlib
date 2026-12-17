//! A `POST /mcp`: one JSON-RPC message.

use ccsrv_http::find_header;
use super::{HttpApp, HttpRequest, HttpResponse, HttpShared, LineHandler};
use serde_json::Value;
use std::time::Instant;

/// The answer to the JSON-RPC message in `request`'s body (read as UTF-8, invalid bytes replaced), from the
/// same `Session::handle_line` a socket line gets. First, a request whose `Content-Type` media type is not
/// `application/json` (compared without regard to case; parameters such as `; charset=utf-8` allowed) is 415,
/// before any session check: a page on a local origin could otherwise send a `text/plain` POST, which browsers
/// send without a CORS preflight, and trigger tool calls; requiring `application/json` forces a preflight,
/// which this server never answers. An `initialize` request (a JSON object whose `method` is `initialize`)
/// opens a new session scoped by its headers as the tool decides (`HttpApp::open_session`),
/// as a socket hello with the same values scopes one, and its response carries the new `Mcp-Session-Id` (500
/// when no id can be made). Any other message needs that header: none is 400, an id no live session has is
/// 404 (the client initializes again). Its scoping headers are ignored: the session keeps the scope it
/// opened with. A reply is 200 `application/json`; a message that gets none (a notification, or a client's
/// response) is 202 with no body. A batch (a JSON array) is answered as `handle_line` answers it, Invalid
/// Request.
pub fn answer_mcp_post<A: HttpApp>(request: &HttpRequest, shared: &HttpShared<A>) -> HttpResponse {
    let headers = &request.headers;
    if !find_header(headers, "Content-Type").is_some_and(|value| {
        value.split_once(';').map_or(value, |(media, _)| media).trim().eq_ignore_ascii_case("application/json")
    }) {
        return HttpResponse::empty(415);
    }
    let message = String::from_utf8_lossy(&request.body);
    if serde_json::from_str::<Value>(&message)
        .is_ok_and(|value| value.get("method").and_then(Value::as_str) == Some("initialize"))
    {
        let session = shared.app.open_session(headers);
        let reply = session.handle_line(&message);
        let Ok(id) = shared.sessions.open(session, Instant::now()) else {
            return HttpResponse::empty(500);
        };
        let mut response = reply_response(reply);
        response.headers.push(("Mcp-Session-Id".to_string(), id));
        return response;
    }
    let Some(id) = find_header(headers, "Mcp-Session-Id") else {
        return HttpResponse::empty(400);
    };
    match shared.sessions.find(id, Instant::now()) {
        Some(session) => reply_response(session.handle_line(&message)),
        None => HttpResponse::empty(404),
    }
}

/// 200 with the JSON reply, or 202 with no body when the message gets none.
fn reply_response(reply: Option<String>) -> HttpResponse {
    match reply {
        Some(reply) => HttpResponse {
            status: 200,
            headers: vec![("Content-Type".to_string(), "application/json".to_string())],
            body: reply.into_bytes(),
        },
        None => HttpResponse::empty(202),
    }
}
