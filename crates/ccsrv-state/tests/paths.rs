use ccsrv_identity::ToolId;
const TOOL: ToolId = ToolId {
    name: "ccting",
    label: "Ting",
    env_prefix: "CCTING",
};
use ccsrv_state::{ensure_state_dir, state_dir, ServerPaths};
use ccsrv_testkit::TempDir;

#[test]
fn overrides_must_be_absolute_and_xdg_precedes_home() {
    let tmp = TempDir::new("home");
    let home = ccsrv_state::paths::canonical_path(&tmp.path);
    assert!(state_dir(&TOOL, Some("relative"), None, Some(&home)).is_err());
    assert!(state_dir(&TOOL, None, Some("relative"), None).is_err());
    assert_eq!(
        state_dir(&TOOL, Some(""), Some("relative"), Some(&home)).unwrap(),
        home.join(".local/state/ccting")
    );
    assert_eq!(
        state_dir(&TOOL, None, home.to_str(), None).unwrap(),
        home.join("ccting")
    );
}

#[cfg(unix)]
#[test]
fn the_same_private_state_dir_is_named_before_and_after_creation() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let tmp = TempDir::new("state");
    symlink(&tmp.path, tmp.join("alias")).unwrap();
    let raw = tmp.join("alias/a/b");
    let resolve = || state_dir(&TOOL, raw.to_str(), None, None).unwrap();
    let dir = resolve();
    assert_eq!(dir, tmp.join("a/b"));
    assert!(ServerPaths::for_state_dir(&TOOL, &dir).is_none());
    ensure_state_dir(&dir).unwrap();
    assert_eq!(dir, resolve());
    for path in [dir.as_path(), dir.parent().unwrap()] {
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o077, 0);
    }
}

#[cfg(unix)]
#[test]
fn the_state_dir_socket_comes_first_then_the_tmp_fallback_keyed_on_identity() {
    let tmp = TempDir::new("paths");
    let p = ServerPaths::for_state_dir(&TOOL, &tmp.path).unwrap();
    assert_eq!(p.pid_file, tmp.join("server.pid"));
    assert_eq!(p.log_file, tmp.join("server.log"));
    assert_eq!(p.http_port_file, tmp.join("http-port"));
    // The fallback is last even when the lexical state socket path is too long to be included.
    let fallback_path = p.sockets.last().unwrap();
    assert_eq!(fallback_path.parent().unwrap(), std::env::temp_dir());
    let fallback = fallback_path.file_name().unwrap().to_str().unwrap();
    assert!(fallback.starts_with("ccting-server-") && fallback.ends_with(".sock"));
    // The identity hash uses eight digest bytes encoded as sixteen hex characters.
    assert_eq!(fallback.len(), "ccting-server-.sock".len() + 16);
    // Another spelling of the same directory reaches the same fallback socket.
    std::fs::create_dir(tmp.join("x")).unwrap();
    let again_dir = tmp.join("x/..");
    let again = ServerPaths::for_state_dir(&TOOL, &again_dir).unwrap();
    for (dir, paths) in [(&tmp.path, &p), (&again_dir, &again)] {
        let in_state = dir.join("server.sock");
        // Match the production 100-byte cutoff, which leaves room below Unix socket path limits.
        if in_state.as_os_str().len() <= 100 {
            assert_eq!(paths.sockets, [in_state, fallback_path.clone()]);
        } else {
            assert_eq!(paths.sockets, [fallback_path.clone()]);
        }
    }
    assert_eq!(again.sockets.last(), p.sockets.last());
    assert_eq!(again.state_id, p.state_id);
    // Repeating the existing x/.. keeps the directory identity while pushing the lexical socket path
    // past the cutoff regardless of the temp directory's length; only the same fallback remains.
    let mut long = tmp.join("x/..");
    while long.join("server.sock").as_os_str().len() <= 100 {
        long = long.join("x/..");
    }
    let alias = ServerPaths::for_state_dir(&TOOL, &long).unwrap();
    assert_eq!(alias.sockets.len(), 1);
    assert_eq!(alias.sockets.last(), p.sockets.last());
    assert_eq!(alias.state_id, p.state_id);
}

#[cfg(windows)]
#[test]
fn the_state_dir_has_one_pipe_and_a_plain_canonical_path() {
    let tmp = TempDir::new("paths");
    ensure_state_dir(&tmp.join("x")).unwrap();
    let dir = state_dir(&TOOL, tmp.path.to_str(), None, None).unwrap();
    assert!(!dir.to_string_lossy().starts_with(r"\\?\"));
    let paths = ServerPaths::for_state_dir(&TOOL, &dir).unwrap();
    assert_eq!(
        paths.sockets,
        [ccsrv_pipes::pipe_name(TOOL.name, &paths.state_id)]
    );
}
