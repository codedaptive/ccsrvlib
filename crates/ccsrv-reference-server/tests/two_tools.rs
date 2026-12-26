mod support;

use ccsrv_daemon::{ServerLock, ServerPaths};
use ccsrv_mcp::{find_header, read_http_port};
use ccsrv_reference_server::{tool_for_name, VERSION};
use ccsrv_testkit::TempDir;
use serde_json::json;
use support::{bin, call, http_post, reach, tool_text, Environment};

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
    let (mut alpha, alpha_server) = reach(tool_for_name("refalpha").unwrap(), &bin(), VERSION, &alpha_env);
    let (mut beta, beta_server) = reach(tool_for_name("refbeta").unwrap(), &bin(), VERSION, &beta_env);
    let alpha_pid = alpha_server.pid();
    let beta_pid = beta_server.pid();
    assert_ne!(alpha_pid, beta_pid);
    assert_ne!(alpha_dir, beta_dir);
    let alpha_paths = ServerPaths::for_state_dir(&alpha_server.tool, &alpha_dir).unwrap();
    let beta_paths = ServerPaths::for_state_dir(&beta_server.tool, &beta_dir).unwrap();
    assert_ne!(alpha_paths.pid_file, beta_paths.pid_file);
    let alpha_port = read_http_port(&alpha_paths.http_port_file).unwrap().unwrap();
    let beta_port = read_http_port(&beta_paths.http_port_file).unwrap().unwrap();
    assert_ne!(alpha_port, beta_port);
    for (stream, state, paths, port, pid, header) in [
        (&mut alpha, &alpha_dir, &alpha_paths, alpha_port, alpha_pid, "Refalpha-Server-Pid"),
        (&mut beta, &beta_dir, &beta_paths, beta_port, beta_pid, "Refbeta-Server-Pid"),
    ] {
        let hello = tool_text(&call(stream, 1, "tools/call", json!({"name":"hello"})));
        assert_eq!(hello["pid"], pid);
        assert_eq!(std::fs::canonicalize(hello["stateDir"].as_str().unwrap()).unwrap(), std::fs::canonicalize(state).unwrap());
        assert_eq!(std::fs::canonicalize(hello["database"].as_str().unwrap()).unwrap(), std::fs::canonicalize(state.join("state.db")).unwrap());
        assert_eq!(hello["starts"], 1);
        let lock = ServerLock::decode(&std::fs::read_to_string(&paths.pid_file).unwrap()).unwrap();
        assert_eq!(lock.pid, pid);
        let init = http_post(port, None, &json!({"jsonrpc":"2.0","id":2,"method":"initialize","params":{}}));
        assert_eq!(init.status, 200);
        assert_eq!(find_header(&init.headers, header), Some(pid.to_string().as_str()));
    }
    #[cfg(not(windows))]
    {
        use ccsrv_db::{persistence_kit::InstallKeyBackup, product_key_backup, ProductName};

        let InstallKeyBackup::Directory(alpha_backup) = product_key_backup(
            &ProductName::new("refalpha").unwrap(), Some(home.clone().into_os_string()),
        ).unwrap();
        let InstallKeyBackup::Directory(beta_backup) = product_key_backup(
            &ProductName::new("refbeta").unwrap(), Some(home.clone().into_os_string()),
        ).unwrap();
        assert_ne!(alpha_backup, beta_backup);
        assert!(alpha_backup.exists());
        assert!(beta_backup.exists());
    }
    alpha_server.stop();
    beta_server.stop();
}
