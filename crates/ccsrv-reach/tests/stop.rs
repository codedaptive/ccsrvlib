#![cfg(unix)]
use ccsrv_identity::ToolId;
const TOOL: ToolId = ToolId {
    name: "ccting",
    label: "Ting",
    env_prefix: "CCTING",
};

use ccsrv_hello::stop_request_id;
use ccsrv_reach::{stop_server, StopWhy};
use ccsrv_server_lock::ServerLock;
use ccsrv_state::{ensure_state_dir, ServerPaths};
use ccsrv_testkit::TempDir;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

const LINE: &str = r#"{"ccting_client":1,"pid":5}"#;
const SUCCESS: &str = r#"{"jsonrpc":"2.0","id":1,"result":{}}"#;
const UNKNOWN_METHOD: &str = r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"Method not found"}}"#;
const LONG: Duration = Duration::from_secs(10);
const SHORT: Duration = Duration::from_millis(300);

type Want = fn(u32, PathBuf) -> Result<bool, StopWhy>;

struct Row {
    case: &'static str,
    chosen: bool,
    reply: Option<&'static str>,
    holds_stream: bool,
    removes_lock: bool,
    exits: bool,
    wait: Duration,
    want: Want,
}

fn no_stop_method(pid: u32, _: PathBuf) -> Result<bool, StopWhy> {
    Err(StopWhy::NoStopMethod {
        version: "0.9.0".into(),
        pid,
    })
}

fn no_reply(pid: u32, _: PathBuf) -> Result<bool, StopWhy> {
    Err(StopWhy::NoReply { pid })
}

fn not_stopped(pid: u32, pid_file: PathBuf) -> Result<bool, StopWhy> {
    Err(StopWhy::NotStopped { pid, pid_file })
}

fn end(child: &mut Child) {
    let _ = child.kill();
    child.wait().unwrap();
}

fn serve(
    listener: UnixListener,
    row: &Row,
    pid_file: PathBuf,
    child: &mut Child,
    returned: Receiver<()>,
) -> Vec<String> {
    let (mut stream, _) = listener.accept().unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    writeln!(stream, r#"{{"ccting":"0.9.0","pid":{}}}"#, child.id()).unwrap();
    let seen = BufReader::new(stream.try_clone().unwrap())
        .lines()
        .take(2)
        .map_while(Result::ok)
        .collect();
    if let Some(reply) = row.reply {
        writeln!(stream, "{reply}").unwrap();
    }
    if row.removes_lock {
        std::fs::remove_file(pid_file).unwrap();
    }
    if row.exits {
        end(child);
    }
    if row.holds_stream {
        let _ = returned.recv();
    }
    seen
}

fn run(row: &Row) -> Option<String> {
    let tmp = TempDir::new("stop");
    let state = tmp.join("s");
    ensure_state_dir(&state).unwrap();
    let paths = ServerPaths::for_state_dir(&TOOL, &state).unwrap();
    let listener = UnixListener::bind(&paths.sockets[0]).unwrap();
    let mut child = Command::new("sleep").arg("30").spawn().unwrap();
    let pid = child.id();
    let lock = ServerLock {
        pid,
        version: "0.9.0".into(),
        socket_path: paths.sockets[0].display().to_string(),
        started_at: 0,
        state_dir: paths.state_dir.display().to_string(),
        state_id: paths.state_id.clone(),
    };
    std::fs::write(&paths.pid_file, lock.encode()).unwrap();
    let (call_returned, returned) = channel();
    let (got, seen) = std::thread::scope(|scope| {
        let server = scope.spawn(|| serve(listener, row, paths.pid_file.clone(), &mut child, returned));
        let got = stop_server(&TOOL, &paths, LINE, &|_| row.chosen, Instant::now() + row.wait);
        drop(call_returned);
        (got.map_err(|failure| failure.why), server.join().unwrap())
    });
    end(&mut child);
    let want = (row.want)(pid, paths.pid_file.clone());
    let asked = match seen.as_slice() {
        [] => !row.chosen,
        [hello, request] => row.chosen && hello == LINE && stop_request_id(request).is_some(),
        _ => false,
    };
    (got != want || !asked).then(|| format!("{}: expected {want:?}, got {got:?}; the server read {seen:?}", row.case))
}

#[test]
fn stop_server_outcomes() {
    let rows = [
        Row {
            case: "answers",
            chosen: true,
            reply: Some(SUCCESS),
            holds_stream: false,
            removes_lock: true,
            exits: true,
            wait: LONG,
            want: |_, _| Ok(true),
        },
        Row {
            case: "predating, error reply",
            chosen: true,
            reply: Some(UNKNOWN_METHOD),
            holds_stream: false,
            removes_lock: false,
            exits: false,
            wait: LONG,
            want: no_stop_method,
        },
        Row {
            case: "predating, closes",
            chosen: true,
            reply: None,
            holds_stream: false,
            removes_lock: false,
            exits: false,
            wait: LONG,
            want: no_stop_method,
        },
        Row {
            case: "silent",
            chosen: true,
            reply: None,
            holds_stream: true,
            removes_lock: false,
            exits: false,
            wait: SHORT,
            want: no_reply,
        },
        Row {
            case: "deadline, lock kept",
            chosen: true,
            reply: Some(SUCCESS),
            holds_stream: false,
            removes_lock: false,
            exits: false,
            wait: SHORT,
            want: not_stopped,
        },
        Row {
            case: "deadline, pid alive",
            chosen: true,
            reply: Some(SUCCESS),
            holds_stream: false,
            removes_lock: true,
            exits: false,
            wait: SHORT,
            want: not_stopped,
        },
        Row {
            case: "not chosen",
            chosen: false,
            reply: None,
            holds_stream: false,
            removes_lock: false,
            exits: false,
            wait: LONG,
            want: |_, _| Ok(false),
        },
    ];
    let failed: Vec<String> = rows.iter().filter_map(run).collect();
    assert!(failed.is_empty(), "{failed:#?}");
}
