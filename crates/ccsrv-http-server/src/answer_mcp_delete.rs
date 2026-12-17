//! A `DELETE /mcp`: a client ending its session.

use ccsrv_http::find_header;
use super::{HttpApp, HttpRequest, HttpResponse, HttpShared};
use std::time::Instant;

/// Ends the session `request`'s `Mcp-Session-Id` names: 200 with an empty body when it was live (not 204,
/// which RFC 9110 forbids to carry the `Content-Length` every response here has), 404 when no live session
/// has that id (one gone idle included, as a `POST` would find it), 400 when the request names none.
pub fn answer_mcp_delete<A: HttpApp>(request: &HttpRequest, shared: &HttpShared<A>) -> HttpResponse {
    HttpResponse::empty(match find_header(&request.headers, "Mcp-Session-Id") {
        None => 400,
        Some(id) if shared.sessions.end(id, Instant::now()) => 200,
        Some(_) => 404,
    })
}
