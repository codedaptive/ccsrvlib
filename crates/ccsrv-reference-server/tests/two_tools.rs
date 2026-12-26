mod support;

use ccsrv_mcp::find_header;
use ccsrv_reference_server::tool_for_name;
use ccsrv_testkit::TempDir;
use serde_json::{json, Value};
use support::{bin, call, http_post, reach, read_port, tool_text, Environment};

#[test]
fn two_tools_share_no_state_dir_lock_port_key_backup_or_database() {
    let tmp = TempDir::new("rt");
    let home = tmp.join("h");
    let xdg = tmp.join("x");
    let alpha_dir = tmp.join("x/refalpha");
    let beta_dir = tmp.join("x/refbeta");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&alpha_dir).unwrap();
    std::fs::create_dir_all(&beta_dir).unwrap();
    std::fs::write(alpha_dir.join("db.key"), [7u8; 32]).unwrap();
    std::fs::write(beta_dir.join("db.key"), [8u8; 32]).unwrap();
    let alpha_env = Environment { home: home.clone(), state: alpha_dir.clone(), xdg: Some(xdg.clone()), extra: vec![] };
    let beta_env = Environment { home: home.clone(), state: beta_dir.clone(), xdg: Some(xdg), extra: vec![] };
    let (mut alpha, alpha_server) = reach(tool_for_name("refalpha").unwrap(), &bin(), &alpha_env);
    let (mut beta, beta_server) = reach(tool_for_name("refbeta").unwrap(), &bin(), &beta_env);
    let alpha_pid = alpha_server.pid();
    let beta_pid = beta_server.pid();
    assert_ne!(alpha_pid, beta_pid);
    for (stream, state, pid, header) in [
        (&mut alpha, &alpha_dir, alpha_pid, "Refalpha-Server-Pid"),
        (&mut beta, &beta_dir, beta_pid, "Refbeta-Server-Pid"),
    ] {
        let hello = tool_text(&call(stream, 1, "tools/call", json!({"name":"hello"})));
        assert_eq!(hello["pid"], pid);
        assert_eq!(hello["stateDir"], state.to_str().unwrap());
        assert_eq!(hello["database"], state.join("state.db").to_str().unwrap());
        assert_eq!(hello["starts"], 1);
        let lock: Value = serde_json::from_slice(&std::fs::read(state.join("server.pid")).unwrap()).unwrap();
        assert_eq!(lock["pid"], pid);
        let init = http_post(read_port(state), None, &json!({"jsonrpc":"2.0","id":2,"method":"initialize","params":{}}));
        assert_eq!(init.status, 200);
        assert_eq!(find_header(&init.headers, header), Some(pid.to_string().as_str()));
    }
    assert_ne!(read_port(&alpha_dir), read_port(&beta_dir));
    let mut names = std::fs::read_dir(&home).unwrap().map(|entry| entry.unwrap().file_name()).collect::<Vec<_>>();
    names.sort();
    assert_eq!(names, vec![std::ffi::OsString::from(".refalpha-key-backup"), std::ffi::OsString::from(".refbeta-key-backup")]);
    let record = |name: &str| {
        let entries = std::fs::read_dir(home.join(name)).unwrap().map(|entry| entry.unwrap().path()).collect::<Vec<_>>();
        assert_eq!(entries.len(), 1);
        std::fs::read(&entries[0]).unwrap()
    };
    assert_ne!(record(".refalpha-key-backup"), record(".refbeta-key-backup"));
    alpha_server.stop();
    beta_server.stop();
}
