//! The machine server's HTTP port, picked before any server runs (spec item 20).

use super::{read_http_port, record_http_port};
use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;

/// The port recorded in `port_file` (`<state>/http-port`), picking and recording a free port on 127.0.0.1
/// first when there is none; with a record it binds nothing. The free port is one the system gives a listener
/// bound on port 0, and that listener is dropped before the port is recorded: install picks the port before
/// any server runs, so nothing here can keep holding it, and the server later binds exactly the recorded port
/// (`start_http_listener`). When another writer's record appeared first, its port is returned. A record that
/// is not a port is the error `read_http_port` gives.
pub fn pick_free_port(port_file: &Path) -> io::Result<u16> {
    if let Some(recorded) = read_http_port(port_file)? {
        return Ok(recorded);
    }
    let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?.local_addr()?.port();
    record_http_port(port_file, port)
}
