mod support;

use ccsrv_daemon::{ServerLock, ServerPaths};
use ccsrv_mcp::find_header;
use ccsrv_reference_server::{tool_for_name, VERSION};
use ccsrv_testkit::TempDir;
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use support::{bin, call, http_post, probe_bin, reach, read_port, reply, send, tool_text, Environment, TIMEOUT};

#[test]
fn an_in_flight_call_survives_a_drain_first_replacement_and_the_next_call_reaches_the_new_binary() {
    let tmp = TempDir::new("rs");
    let env = Environment {
        home: tmp.join("h"), state: tmp.join("s"), xdg: None,
        extra: vec![("REFSWAP_DAEMON_INSTALL_CHECK_MS".into(), "50".into())],
    };
    std::fs::create_dir_all(&env.home).unwrap();
    std::fs::create_dir_all(tmp.join("bin")).unwrap();
    let exe = tmp.join("bin/srv");
    std::fs::copy(bin(), &exe).unwrap();
    let tool = tool_for_name("refswap").unwrap();
    let (mut stream, old_server) = reach(tool, &exe, VERSION, &env);
    let old = old_server.pid();
    let hello = call(&mut stream, 1, "tools/call", json!({"name":"hello"}));
    assert_eq!(tool_text(&hello)["pid"], old);
    send(&mut stream, 2, "tools/call", json!({"name":"wait"}));

    let port = read_port(&env.state);
    let init = http_post(port, None, &json!({"jsonrpc":"2.0","id":3,"method":"initialize","params":{}}));
    assert_eq!(init.status, 200);
    let session = find_header(&init.headers, "Mcp-Session-Id").unwrap();
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let response = http_post(port, Some(session), &json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"hello"}}));
        assert_eq!(response.status, 200);
        let body: Value = serde_json::from_slice(&response.body).unwrap();
        if tool_text(&body)["waiting"] == 1 { break; }
        assert!(Instant::now() < deadline, "wait call did not become active");
        std::thread::sleep(Duration::from_millis(10));
    }
    let new_exe = tmp.join("bin/srv.new");
    std::fs::copy(probe_bin(), &new_exe).unwrap();
    #[cfg(windows)]
    std::fs::rename(&exe, tmp.join("bin/srv.old")).unwrap();
    std::fs::rename(&new_exe, &exe).unwrap();
    let answer = reply(&mut stream);
    assert_eq!(answer["id"], 2);
    assert_eq!(tool_text(&answer), json!({"pid":old,"draining":true}));
    old_server.wait();
    let (mut stream, new_server) = reach(tool, &exe, "1.1.0", &env);
    let new = new_server.pid();
    let init = call(&mut stream, 5, "initialize", json!({}));
    assert_eq!(init["result"]["serverInfo"]["version"], "1.1.0");
    let hello = call(&mut stream, 6, "tools/call", json!({"name":"hello"}));
    assert_eq!(tool_text(&hello)["pid"], new);
    assert_ne!(new, old);
    let paths = ServerPaths::for_state_dir(&tool, &env.state).unwrap();
    let lock = ServerLock::decode(&std::fs::read_to_string(&paths.pid_file).unwrap()).unwrap();
    assert_eq!(lock.pid, new);
    new_server.stop();
}
