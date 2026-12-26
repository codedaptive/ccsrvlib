mod support;

use ccsrv_mcp::find_header;
use ccsrv_reference_server::tool_for_name;
use ccsrv_testkit::TempDir;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::Stdio;
use std::sync::mpsc;
use support::{bin, http_post, read_port, tool_text, Environment, Server, TIMEOUT};

#[test]
fn a_client_initializes_over_http_and_over_the_relay() {
    let tmp = TempDir::new("rh");
    let env = Environment { home: tmp.join("h"), state: tmp.join("s"), xdg: None, extra: vec![] };
    std::fs::create_dir_all(&env.home).unwrap();
    let tool = tool_for_name("refhttp").unwrap();
    let server = Server::new(&bin(), tool, &env);
    let mut relay = env.command(&bin(), &tool, "relay")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let relay_pid = relay.id();
    let mut input = relay.stdin.take().unwrap();
    let output = relay.stdout.take().unwrap();
    *server.child.lock().unwrap() = Some(relay);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines() {
            if tx.send(line).is_err() { break; }
        }
    });
    writeln!(input, "{}", json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}})).unwrap();
    input.flush().unwrap();
    let init: Value = serde_json::from_str(&rx.recv_timeout(TIMEOUT).unwrap().unwrap()).unwrap();
    assert_eq!(init["result"]["serverInfo"]["name"], "refhttp");
    writeln!(input, "{}", json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"hello"}})).unwrap();
    input.flush().unwrap();
    let hello: Value = serde_json::from_str(&rx.recv_timeout(TIMEOUT).unwrap().unwrap()).unwrap();
    let pid = tool_text(&hello)["pid"].as_u64().unwrap();
    assert_ne!(pid, u64::from(relay_pid));

    let port = read_port(&env.state);
    let init = http_post(port, None, &json!({"jsonrpc":"2.0","id":3,"method":"initialize","params":{}}));
    assert_eq!(init.status, 200);
    let session = find_header(&init.headers, "Mcp-Session-Id").unwrap();
    assert_eq!(find_header(&init.headers, "Refhttp-Server-Pid"), Some(pid.to_string().as_str()));
    let body: Value = serde_json::from_slice(&init.body).unwrap();
    assert_eq!(body["result"]["serverInfo"]["name"], "refhttp");
    let hello = http_post(port, Some(session), &json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"hello"}}));
    assert_eq!(hello.status, 200);
    assert_eq!(tool_text(&serde_json::from_slice(&hello.body).unwrap())["pid"], pid);
    drop(input);
    server.wait();
    server.stop();
}
