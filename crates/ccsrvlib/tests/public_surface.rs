use ccsrvlib::{daemon, ipc, lock, mcp, relay};
use std::path::PathBuf;

#[test]
fn public_surface() {
    let _: daemon::ToolId = daemon::ToolId {
        name: "example",
        label: "Example",
        env_prefix: "EXAMPLE",
    };
    let _: fn(&str, &str) -> PathBuf = ipc::pipe_name;
    let _: lock::lockfile::LockSnapshot = lock::lockfile::LockSnapshot {
        raw: String::new(),
        dev: 0,
        ino: 0,
    };
    let _: mcp::HttpSessions<()> = Default::default();
    let _: Option<relay::ReachFailure> = None;
}
