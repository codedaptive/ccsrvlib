use super::{tool_state_dir, ClientHello, VERSION};
use ccsrv_daemon::{ServerPaths, ToolId};
use ccsrv_ipc::LocalStream;
use ccsrv_relay::{connect_with_hello_line, server_candidates, ServerConnect, SERVER_HELLO_TIMEOUT};
use serde_json::json;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::time::{Duration, Instant};

const STOP_WAIT: Duration = Duration::from_secs(60);
const STOP_POLL: Duration = Duration::from_millis(20);

pub fn run_stop(tool: &ToolId) -> Result<bool, String> {
    let Some(paths) = ServerPaths::for_state_dir(tool, &tool_state_dir(tool)?) else {
        return Ok(false);
    };
    let hello = ClientHello { pid: std::process::id(), host_pid: None }.to_line(tool);
    for socket in server_candidates(&paths) {
        let answered = connect_with_hello_line(tool, &socket, VERSION, SERVER_HELLO_TIMEOUT, &hello);
        if let ServerConnect::Connected(stream) = answered {
            let deadline = Instant::now() + STOP_WAIT;
            let _ = request_stop(stream);
            return wait_until_gone(&paths.pid_file, deadline).map(|()| true);
        }
    }
    Ok(false)
}

fn request_stop(mut stream: LocalStream) -> std::io::Result<usize> {
    let _ = stream.set_read_timeout(Some(STOP_WAIT));
    writeln!(stream, "{}", json!({"jsonrpc": "2.0", "id": 1, "method": "server/stop"}))?;
    BufReader::new(stream).read_line(&mut String::new())
}

fn wait_until_gone(pid_file: &Path, deadline: Instant) -> Result<(), String> {
    while pid_file.exists() {
        if Instant::now() >= deadline {
            return Err(format!("the server did not stop: {} is still there", pid_file.display()));
        }
        std::thread::sleep(STOP_POLL);
    }
    Ok(())
}
