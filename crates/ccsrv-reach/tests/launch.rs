#![cfg(unix)]
use ccsrv_identity::ToolId;
const TOOL: ToolId = ToolId {
    name: "ccting",
    label: "Ting",
    env_prefix: "CCTING",
};

use ccsrv_reach::{reach_server, ReachFailure, ReachWhy};
use ccsrv_testkit::TempDir;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::sync::mpsc::channel;
use std::time::Duration;

const LINE: &str = r#"{"ccting_client":1,"pid":5}"#;

fn greet(listener: UnixListener, version: &'static str) -> String {
    let (mut stream, _) = listener.accept().unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    writeln!(stream, r#"{{"ccting":"{version}","pid":1}}"#).unwrap();
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).unwrap();
    line
}

#[test]
fn a_missing_server_is_started_in_the_new_state_dir_and_its_result_is_respected() {
    let tmp = TempDir::new("launch");
    let state = tmp.join("new");
    let (send, recv) = channel();
    let start_result = std::cell::Cell::new(None);
    let connection = reach_server(
        &TOOL,
        &state,
        "1.2.3",
        LINE,
        &|older| {
            assert!(!older);
            assert!(!state.exists());
            true
        },
        &|paths| {
            assert!(state.is_dir());
            assert_eq!(paths.state_dir, state);
            let listener =
                UnixListener::bind(&paths.sockets[0]).inspect_err(|e| start_result.set(e.raw_os_error()))?;
            send.send(std::thread::spawn(move || greet(listener, "1.2.3")))
                .unwrap();
            Ok(())
        },
    );
    assert_eq!(start_result.get(), None);
    drop(connection.unwrap());
    let server = recv.try_recv().unwrap();
    assert_eq!(server.join().unwrap(), format!("{LINE}\n"));
}

#[test]
fn refusing_a_start_creates_nothing() {
    let tmp = TempDir::new("refuse");
    let dir = tmp.join("missing");
    let result = reach_server(&TOOL, &dir, "1", LINE, &|_| false, &|_| {
        panic!("started after refusal")
    });
    assert!(
        matches!(result,Err(ReachFailure { why: ReachWhy::StartRefused {state_dir,older_answered:false}, .. }) if state_dir==dir)
    );
    assert!(!dir.exists());
}
