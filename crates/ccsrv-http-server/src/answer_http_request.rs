//! The router of the machine server's HTTP transport.

use ccsrv_http::find_header;
use super::{answer_mcp_delete, answer_mcp_post, is_local_host, is_local_origin};
use super::{HttpApp, HttpRequest, HttpResponse, HttpShared};

/// The response to `request`, with `<Name>-Server-Pid: <server_pid>` on every one. Checked in order: a
/// missing `Host` is 400 and a non-local one 403; an `Origin` that is present and not local is 403 (an absent
/// one is allowed: clients other than browsers send none); a path other than `/mcp` is 404; then `POST` and
/// `DELETE` are answered by `answer_mcp_post` and `answer_mcp_delete`, and every other method, `GET` included
/// (this server opens no SSE stream), is 405 with `Allow: POST, DELETE`.
pub fn answer_http_request<A: HttpApp>(request: &HttpRequest, shared: &HttpShared<A>) -> HttpResponse {
    let mut response = route(request, shared);
    response
        .headers
        .push((shared.tool.header("Server-Pid"), shared.server_pid.to_string()));
    response
}

fn route<A: HttpApp>(request: &HttpRequest, shared: &HttpShared<A>) -> HttpResponse {
    match find_header(&request.headers, "Host") {
        None => return HttpResponse::empty(400),
        Some(host) if !is_local_host(host) => return HttpResponse::empty(403),
        Some(_) => {}
    }
    if find_header(&request.headers, "Origin").is_some_and(|origin| !is_local_origin(origin)) {
        return HttpResponse::empty(403);
    }
    if request.path != "/mcp" {
        return HttpResponse::empty(404);
    }
    match request.method.as_str() {
        "POST" => answer_mcp_post(request, shared),
        "DELETE" => answer_mcp_delete(request, shared),
        _ => HttpResponse {
            headers: vec![("Allow".to_string(), "POST, DELETE".to_string())],
            ..HttpResponse::empty(405)
        },
    }
}
