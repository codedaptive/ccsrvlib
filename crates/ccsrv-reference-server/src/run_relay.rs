use super::{tool_state_dir, ClientHello, Session, STOP_WAIT};
use ccsrv_daemon::{is_older_release, Drain, ServerPaths, ToolId};
use ccsrv_relay::{
    current_parent_pid, parse_daemon_retry, parse_host_ppid, ppid_poll, reach_server, run_proxy, spawn_detached_server,
    spawn_ppid_watchdog, ProxyLink,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;
use std::time::Instant;

pub fn run_relay(tool: &ToolId, version: &'static str) -> Result<(), String> {
    let tool = *tool;
    let env = |suffix: &str| std::env::var(tool.env(suffix)).ok();
    let state_dir = tool_state_dir(&tool)?;
    let host = parse_host_ppid(env("HOST_PPID").as_deref());
    let pid = std::process::id();
    if let Some(poll) = ppid_poll(env("PPID_POLL_MS").as_deref()) {
        spawn_ppid_watchdog(current_parent_pid(), host, poll, current_parent_pid, move |reason| {
            eprintln!("{} relay: {reason}", tool.label);
            std::process::exit(0)
        });
    }
    let local = Session {
        tool,
        pid,
        version,
        state_dir: state_dir.clone(),
        database: PathBuf::new(),
        starts: 0,
        drain: Drain::new(),
        waiting: Arc::new(AtomicUsize::new(0)),
    };
    let link = ProxyLink::new(&tool, local, Box::new(std::io::stdout()));
    let retry = parse_daemon_retry(env("DAEMON_RETRY_MS").as_deref(), env("DAEMON_RETRY_MAX_MS").as_deref());
    let hello = ClientHello { pid, host_pid: host }.to_line(&tool);
    let stop_hello = hello.clone();
    let connect = move || {
        let start = |paths: &ServerPaths| spawn_detached_server(&tool, paths, &[tool.name, "serve"]);
        let replace = |older: bool| !older || replace_older(&tool, &state_dir, version, &stop_hello);
        reach_server(&tool, &state_dir, version, &hello, &replace, &start).map_err(|e| e.to_string())
    };
    run_proxy(link, connect, retry, std::io::stdin().lock()).map_err(|e| e.to_string())
}

fn replace_older(tool: &ToolId, state_dir: &Path, version: &str, hello_line: &str) -> bool {
    let Some(paths) = ServerPaths::for_state_dir(tool, state_dir) else {
        return true;
    };
    match ccsrv_relay::stop_server(
        tool,
        &paths,
        hello_line,
        &|hello| is_older_release(&hello.version, version),
        Instant::now() + STOP_WAIT,
    ) {
        Ok(_) => true,
        Err(why) => {
            eprintln!("{} relay: cannot replace the older server: {why}", tool.label);
            false
        }
    }
}
