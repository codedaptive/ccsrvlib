use super::{write_http_response, CloseReason, HttpResponse};
use ccsrv_identity::ToolId;
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex};

pub(crate) struct Reply {
    pub(crate) writer: TcpStream,
    pub(crate) in_flight: bool,
    pub(crate) answered: bool,
}

pub(crate) fn http_drain_closer(
    reply: Arc<Mutex<Reply>>,
    shutter: TcpStream,
    tool: ToolId,
    server_pid: u32,
) -> impl Fn(CloseReason) {
    move |reason| {
        if reason == CloseReason::Limit {
            if let Some(mut state) = reply.try_lock().ok().filter(|s| s.in_flight && !s.answered) {
                if state.writer.set_nonblocking(true).is_ok() {
                    let _ = write_http_response(&mut state.writer, &drain_response(tool, server_pid));
                }
                state.answered = true;
            }
        }
        let _ = shutter.shutdown(Shutdown::Both);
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
