use super::{server_candidates, StopFailure, StopWhy, SERVER_HELLO_TIMEOUT};
use ccsrv_hello::{is_stop_reply, read_server_hello, stop_request_line, ServerHello};
use ccsrv_identity::ToolId;
use ccsrv_local::LocalStream;
use ccsrv_process::is_process_alive;
use ccsrv_server_lock::ServerLock;
use ccsrv_state::ServerPaths;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::path::Path;
use std::time::{Duration, Instant};

const STOP_POLL: Duration = Duration::from_millis(20);
const STOP_REQUEST_ID: u64 = 1;

enum StopAnswer {
    Accepted,
    NotSupported,
    Silent,
}

pub fn stop_server(
    tool: &ToolId,
    paths: &ServerPaths,
    hello_line: &str,
    which: &dyn Fn(&ServerHello) -> bool,
    deadline: Instant,
) -> Result<bool, StopFailure> {
    let failure = |why| StopFailure { label: tool.label, why };
    for socket in server_candidates(paths) {
        let Ok(mut stream) = LocalStream::connect(&socket) else {
            continue;
        };
        let hello_timeout = SERVER_HELLO_TIMEOUT.min(time_left(deadline));
        let Some(hello) = read_server_hello(tool, &mut stream, hello_timeout) else {
            continue;
        };
        if !which(&hello) {
            return Ok(false);
        }
        match request_stop(stream, hello_line, deadline) {
            StopAnswer::Accepted => {}
            StopAnswer::NotSupported => {
                return Err(failure(StopWhy::NoStopMethod {
                    version: hello.version,
                    pid: hello.pid,
                }));
            }
            StopAnswer::Silent => return Err(failure(StopWhy::NoReply { pid: hello.pid })),
        }
        if !stopped_by(deadline, &paths.pid_file, hello.pid) {
            return Err(failure(StopWhy::NotStopped {
                pid: hello.pid,
                pid_file: paths.pid_file.clone(),
            }));
        }
        return Ok(true);
    }
    Ok(false)
}

fn time_left(deadline: Instant) -> Duration {
    deadline
        .saturating_duration_since(Instant::now())
        .max(Duration::from_millis(1))
}

fn request_stop(mut stream: LocalStream, hello_line: &str, deadline: Instant) -> StopAnswer {
    let written = writeln!(stream, "{hello_line}")
        .and_then(|()| writeln!(stream, "{}", stop_request_line(STOP_REQUEST_ID)));
    if written.is_err() {
        return StopAnswer::NotSupported;
    }
    let _ = stream.set_read_timeout(Some(time_left(deadline)));
    let mut line = String::new();
    match BufReader::new(stream).read_line(&mut line) {
        Ok(_) if is_stop_reply(&line, STOP_REQUEST_ID) => StopAnswer::Accepted,
        Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => StopAnswer::Silent,
        _ => StopAnswer::NotSupported,
    }
}

fn stopped_by(deadline: Instant, pid_file: &Path, pid: u32) -> bool {
    loop {
        let released = match std::fs::read_to_string(pid_file) {
            Ok(text) => ServerLock::decode(&text).is_some_and(|lock| lock.pid != pid),
            Err(_) => true,
        };
        if released && !is_process_alive(pid) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(STOP_POLL);
    }
}
