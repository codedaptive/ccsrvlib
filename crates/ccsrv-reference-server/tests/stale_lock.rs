mod support;

use ccsrv_daemon::{ensure_state_dir, ServerLock, ServerPaths};
use ccsrv_reference_server::{tool_for_name, VERSION};
use ccsrv_testkit::{dead_pid, TempDir};
use serde_json::json;
use support::{bin, call, reach, tool_text, Environment};

#[test]
fn a_lock_naming_a_dead_pid_is_cleared_and_the_new_server_takes_it() {
    let tmp = TempDir::new("stale");
    let env = Environment { home: tmp.join("h"), state: tmp.join("s"), xdg: None, extra: vec![] };
    std::fs::create_dir_all(&env.home).unwrap();
    let tool = tool_for_name("refstale").unwrap();
    ensure_state_dir(&env.state).unwrap();
    let paths = ServerPaths::for_state_dir(&tool, &env.state).unwrap();
    let dead = dead_pid();
    let lock = ServerLock {
        pid: dead,
        version: VERSION.into(),
        socket_path: paths.sockets[0].to_string_lossy().into_owned(),
        started_at: 1,
        state_dir: env.state.to_string_lossy().into_owned(),
        state_id: paths.state_id.clone(),
    };
    std::fs::write(&paths.pid_file, lock.encode()).unwrap();

    let (mut stream, server) = reach(tool, &bin(), VERSION, &env);
    let hello = call(&mut stream, 1, "tools/call", json!({"name":"hello"}));
    assert_eq!(tool_text(&hello)["pid"], server.pid());
    let lock = ServerLock::decode(&std::fs::read_to_string(&paths.pid_file).unwrap()).unwrap();
    assert_eq!(lock.pid, server.pid());
    assert_ne!(lock.pid, dead);
    server.stop();
}
