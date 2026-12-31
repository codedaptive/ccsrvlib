use super::{write_http_response, CloseReason, HttpResponse};
use ccsrv_identity::ToolId;
use ccsrv_ready::lock_ignoring_poison;
use std::io;
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex, TryLockError};
use std::thread;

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
) -> impl Fn(CloseReason) + Send + Sync + 'static {
    move |reason| {
        let closes_later = match reason {
            CloseReason::Cut => false,
            CloseReason::Idle => matches!(reply.try_lock(), Err(TryLockError::WouldBlock)),
            CloseReason::Limit => spawn_limit_close(reply.clone(), &shutter, tool, server_pid).is_ok(),
        };
        if !closes_later {
            let _ = shutter.shutdown(Shutdown::Both);
        }
    }
}

fn spawn_limit_close(
    reply: Arc<Mutex<Reply>>,
    shutter: &TcpStream,
    tool: ToolId,
    server_pid: u32,
) -> io::Result<()> {
    let shutter = shutter.try_clone()?;
    thread::Builder::new().spawn(move || {
        let mut state = lock_ignoring_poison(&reply);
        if state.in_flight && !state.answered {
            state.answered = true;
            let _ = write_http_response(&mut state.writer, &drain_response(tool, server_pid));
        }
        drop(state);
        let _ = shutter.shutdown(Shutdown::Both);
    })?;
    Ok(())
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
