//! Starting the machine server's HTTP listener.

use super::{accept_http_connections, read_http_port, record_http_port, HttpApp, HttpListener, HttpSessions, HttpShared};
use ccsrv_identity::ToolId;
use std::collections::HashMap;
use std::io::{self, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

/// Listens for MCP over HTTP on 127.0.0.1 at the port recorded in `port_file`, never on another port, since
/// every client's URL names the recorded one, and never on all interfaces (spec item 20). When none is
/// recorded it binds a free port first and records the port it holds (`record_http_port`), so no port is
/// recorded before this listener holds it; when another writer's record wins, it listens on that one
/// instead. Its accept loop (`accept_http_connections`) serves `app`
/// of a session whose `initialize` names none, and ends when `stopping` is set. When the port cannot be read,
/// recorded or bound (another program holds it), writes one line to `log` saying so and that the socket keeps
/// serving, and returns None: HTTP is never a reason for the server not to start.
pub fn start_http_listener<A: HttpApp>(
    tool: &ToolId,
    port_file: &Path,
    app: Arc<A>,
    stopping: Arc<AtomicBool>,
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
        connections,
        thread: Some(std::thread::spawn(move || {
            accept_http_connections(
                listener,
                Arc::new(HttpShared {
                    tool,
                    app,
                    sessions: HttpSessions::default(),
                    server_pid: std::process::id(),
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
