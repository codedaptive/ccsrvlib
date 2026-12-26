mod support;

use ccsrv_mcp::find_header;
use ccsrv_reference_server::tool_for_name;
use ccsrv_testkit::TempDir;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::Stdio;
use std::sync::mpsc;
use support::{bin, http_post, probe_bin, reach, read_port, tool_text, Environment, Server, TIMEOUT};

#[test]
fn a_relay_replaces_an_older_release_with_its_own() {
    let tmp = TempDir::new("ro");
    let env = Environment { home: tmp.join("h"), state: tmp.join("s"), xdg: None, extra: vec![] };
    std::fs::create_dir_all(&env.home).unwrap();
    let tool = tool_for_name("refrelay").unwrap();
    let (stream, probe_server) = reach(tool, &probe_bin(), "1.1.0", &env);
    let old = probe_server.pid();
    drop(stream);

    let server = Server::new(&bin(), tool, &env);
    let mut relay = env.command(&bin(), &tool, "relay")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut input = relay.stdin.take().unwrap();
    let output = relay.stdout.take().unwrap();
    *server.child.lock().unwrap() = Some(relay);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines() {
            if tx.send(line).is_err() { break; }
        }
    });
    writeln!(input, "{}", json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"hello"}})).unwrap();
    input.flush().unwrap();
    let hello: Value = serde_json::from_str(&rx.recv_timeout(TIMEOUT).unwrap().unwrap()).unwrap();
    let new = tool_text(&hello)["pid"].as_u64().unwrap();
    assert_ne!(new, u64::from(old));
    probe_server.wait();

    let init = http_post(read_port(&env.state), None, &json!({"jsonrpc":"2.0","id":2,"method":"initialize","params":{}}));
    assert_eq!(init.status, 200);
    assert_eq!(find_header(&init.headers, "Refrelay-Server-Pid"), Some(new.to_string().as_str()));
    let body: Value = serde_json::from_slice(&init.body).unwrap();
    assert_eq!(body["result"]["serverInfo"]["version"], env!("CARGO_PKG_VERSION"));
    assert_ne!(body["result"]["serverInfo"]["version"], "1.1.0");
    drop(input);
    server.wait();
    server.stop();
}
