use super::{write_http_response, CloseReason, HttpResponse};
use ccsrv_identity::ToolId;
use ccsrv_ready::lock_ignoring_poison;
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex};

pub(crate) struct Reply {
    pub(crate) writer: TcpStream,
    pub(crate) in_flight: bool,
    pub(crate) answered: bool,
}

pub(crate) fn http_drain_closer(
    reply: Arc<Mutex<Reply>>,
    tool: ToolId,
    server_pid: u32,
) -> impl Fn(CloseReason) {
    move |reason| {
        let mut reply = lock_ignoring_poison(&reply);
        if reason == CloseReason::Limit && reply.in_flight && !reply.answered {
            let _ = write_http_response(&mut reply.writer, &drain_response(tool, server_pid));
            reply.answered = true;
        }
        let _ = reply.writer.shutdown(Shutdown::Both);
    }
}

pub(crate) fn drain_response(tool: ToolId, server_pid: u32) -> HttpResponse {
    HttpResponse {
        headers: vec![
            ("Retry-After".into(), "1".into()),
            close_header(),
            (tool.header("Server-Pid"), server_pid.to_string()),
        ],
        ..HttpResponse::empty(503)
    }
}

pub(crate) fn close_header() -> (String, String) {
    ("Connection".to_string(), "close".to_string())
}
