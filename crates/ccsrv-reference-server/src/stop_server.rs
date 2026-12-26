use super::ClientHello;
use ccsrv_daemon::{ServerHello, ServerLock, ServerPaths, ToolId};
use ccsrv_ipc::LocalStream;
use ccsrv_relay::{read_server_hello, server_candidates, SERVER_HELLO_TIMEOUT};
use serde_json::json;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::time::{Duration, Instant};

const STOP_WAIT: Duration = Duration::from_secs(60);
const STOP_POLL: Duration = Duration::from_millis(20);

pub fn stop_server(tool: &ToolId, paths: &ServerPaths, which: &dyn Fn(&ServerHello) -> bool) -> Result<bool, String> {
    for socket in server_candidates(paths) {
        let Ok(mut stream) = LocalStream::connect(&socket) else {
            continue;
        };
        let Some(hello) = read_server_hello(tool, &mut stream, SERVER_HELLO_TIMEOUT) else {
            continue;
        };
        if !which(&hello) {
            return Ok(false);
        }
        let _ = request_stop(tool, stream);
        return wait_until_released(&paths.pid_file, hello.pid).map(|()| true);
    }
    Ok(false)
}

fn request_stop(tool: &ToolId, mut stream: LocalStream) -> std::io::Result<usize> {
    let _ = stream.set_read_timeout(Some(STOP_WAIT));
    writeln!(stream, "{}", ClientHello { pid: std::process::id(), host_pid: None }.to_line(tool))?;
    writeln!(stream, "{}", json!({"jsonrpc": "2.0", "id": 1, "method": "server/stop"}))?;
    BufReader::new(stream).read_line(&mut String::new())
}

fn wait_until_released(pid_file: &Path, pid: u32) -> Result<(), String> {
    let deadline = Instant::now() + STOP_WAIT;
    loop {
        let Ok(text) = std::fs::read_to_string(pid_file) else {
            return Ok(());
        };
        if ServerLock::decode(&text).is_some_and(|lock| lock.pid != pid) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(format!("the server (pid {pid}) did not stop: {} still names it", pid_file.display()));
        }
        std::thread::sleep(STOP_POLL);
    }
}
