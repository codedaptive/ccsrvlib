#![cfg(unix)]

use ccsrv_daemon::{ConnectionHandler, Drain};
use ccsrv_reference_server::{tool_for_name, Session, SocketHandler};
use serde_json::{json, Value};
use std::io::{Cursor, Read};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::sync::Arc;
use std::time::Duration;

#[test]
fn socket_handler_answers_calls_and_notifications_while_draining() {
    let cases = [
        ("draining call", true, json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"hello"}}),
            vec![json!({"jsonrpc":"2.0","id":7,"error":{"code":-32000,"message":"refdrain server is draining; call again"}})]),
        ("draining notification", true, json!({"jsonrpc":"2.0","method":"notifications/initialized"}), vec![]),
        ("active ping", false, json!({"jsonrpc":"2.0","id":8,"method":"ping"}),
            vec![json!({"jsonrpc":"2.0","id":8,"result":{}})]),
    ];
    for (name, draining, message, expected) in cases {
        let drain = Drain::new();
        if draining {
            drain.stop(Duration::ZERO, Duration::ZERO);
        }
        let session = Session {
            tool: tool_for_name("refdrain").unwrap(),
            pid: 41,
            version: "9.8.7",
            state_dir: "state".into(),
            database: "state/state.db".into(),
            starts: 0,
            drain,
            waiting: Arc::new(AtomicUsize::new(0)),
        };
        let handler = SocketHandler { session, stop: Arc::new(AtomicBool::new(false)) };
        let (output, mut peer) = UnixStream::pair().unwrap();
        let input = Box::new(Cursor::new(format!("{message}\n")));
        handler.serve(None, true, input, output).unwrap();
        let mut received = String::new();
        peer.read_to_string(&mut received).unwrap();
        let replies: Vec<Value> = received.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
        assert_eq!(replies, expected, "{name}");
    }
}
