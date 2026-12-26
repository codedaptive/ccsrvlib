use super::{accept_http_connections, read_http_port, record_http_port};
use super::{Drain, HttpApp, HttpListener, HttpSessions, HttpShared};
use ccsrv_identity::ToolId;
use std::collections::HashMap;
use std::io::{self, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

pub fn start_http_listener<A: HttpApp>(
    tool: &ToolId,
    port_file: &Path,
    app: Arc<A>,
    stopping: Arc<AtomicBool>,
    drain: Drain,
    log: &mut dyn Write,
) -> Option<HttpListener> {
    let (listener, port) = match listen_on_recorded_port(port_file) {
        Ok(bound) => bound,
        Err(reason) => {
            let _ = writeln!(log, "MCP over HTTP is off: {reason}; sessions use the socket.");
            return None;
        }
    };
    let connections = Arc::new(Mutex::new(HashMap::new()));
    let (accepted, loop_stopping, tool) = (connections.clone(), stopping.clone(), *tool);
    Some(HttpListener {
        port,
        drain: drain.clone(),
        connections,
        thread: Some(std::thread::spawn(move || {
            accept_http_connections(
                listener,
                Arc::new(HttpShared {
                    tool,
                    app,
                    sessions: HttpSessions::default(),
                    server_pid: std::process::id(),
                    drain,
                }),
                accepted,
                loop_stopping,
            )
        })),
        stopping,
    })
}

/// The listener on the recorded port and that port. With no record, the listener is bound before its port is
/// recorded and is never released in between, since a released port can be taken by another socket while
/// clients already connect to it. Err is the reason to log.
fn listen_on_recorded_port(port_file: &Path) -> Result<(TcpListener, u16), String> {
    let no_port = |e: io::Error| format!("no port from {} ({e})", port_file.display());
    let listen = |port: u16| {
        TcpListener::bind((Ipv4Addr::LOCALHOST, port))
            .map(|listener| (listener, port))
            .map_err(|e| format!("cannot listen on 127.0.0.1:{port} ({e})"))
    };
    if let Some(port) = read_http_port(port_file).map_err(no_port)? {
        return listen(port);
    }
    let (fresh, _) = listen(0)?;
    let bound = fresh.local_addr().map_err(no_port)?.port();
    let recorded = record_http_port(port_file, bound).map_err(no_port)?;
    if recorded == bound {
        return Ok((fresh, bound));
    }
    // Another writer's record won: its port is the one clients use.
    drop(fresh);
    listen(recorded)
}
