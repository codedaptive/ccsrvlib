use super::{open_tool_db, tool_state_dir, Session, SocketHandler};
use ccsrv_daemon::{
    arm_stop_signal, clear_stale_server_lock, client_sweep_interval, ensure_state_dir, BoundServer, install_changed_line, install_changed_reason,
    install_check_interval, wait_for_stop_signal, DaemonStartError, Drain, HostDaemon, InstallStamp, ServerPaths,
    ToolId,
};
use ccsrv_mcp::start_http_listener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DRAIN_LIMIT: Duration = Duration::from_secs(30);
const CANCEL_GRACE: Duration = Duration::from_secs(5);
const CLOSE_WAIT: Duration = Duration::from_secs(2);

pub fn run_server(tool: &ToolId, version: &'static str) -> Result<(), String> {
    arm_stop_signal();
    let install = running_install()?;
    let paths = server_paths(tool)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?;
    let started_at = u64::try_from(now.as_millis()).map_err(|e| e.to_string())?;
    let Some(bound) = bind(tool, &paths, version, started_at)? else {
        eprintln!("{} another server holds {}; exiting.", tool.log_prefix(), paths.pid_file.display());
        return Ok(());
    };
    let pid = std::process::id();
    let (database, starts) = match open_tool_db(tool, &paths.state_dir, pid) {
        Ok(opened) => opened,
        Err(why) => {
            bound.abandon();
            return Err(why);
        }
    };
    let drain = Drain::new();
    let session = Session {
        tool: *tool,
        pid,
        version,
        state_dir: paths.state_dir.clone(),
        database,
        starts,
        drain: drain.clone(),
        waiting: Arc::new(AtomicUsize::new(0)),
    };
    let http = start_http_listener(
        tool,
        &paths.http_port_file,
        Arc::new(session.clone()),
        Arc::new(AtomicBool::new(false)),
        drain.clone(),
        &mut std::io::stderr(),
    );
    let stop = Arc::new(AtomicBool::new(false));
    let daemon = bound.serve(Arc::new(SocketHandler { session, stop: stop.clone() }), drain.clone());
    watch(tool, &daemon, install, version);
    eprintln!("{} serving {} (pid {pid})", tool.log_prefix(), paths.state_dir.display());
    wait_for_stop(tool, &daemon, &stop);
    let end = drain.stop(DRAIN_LIMIT, CANCEL_GRACE);
    if let Some(mut http) = http {
        http.stop();
    }
    daemon.stop(CLOSE_WAIT);
    eprintln!("{} stopped ({end:?})", tool.log_prefix());
    Ok(())
}

fn bind(
    tool: &ToolId,
    paths: &ServerPaths,
    version: &'static str,
    started_at: u64,
) -> Result<Option<BoundServer>, String> {
    let outcome = match HostDaemon::<SocketHandler>::bind(tool, paths, version, started_at) {
        Err(DaemonStartError::LockHeld { contents: Some(text), .. })
            if clear_stale_server_lock(&paths.pid_file, &text, false) =>
        {
            HostDaemon::<SocketHandler>::bind(tool, paths, version, started_at)
        }
        other => other,
    };
    match outcome {
        Ok(bound) => Ok(Some(bound)),
        Err(DaemonStartError::LockHeld { .. }) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

fn running_install() ->Result<(PathBuf, InstallStamp), String> {
    let exe = std::env::current_exe().and_then(std::fs::canonicalize);
    let exe = exe.map_err(|e| format!("cannot find this program's file: {e}"))?;
    let stamp = InstallStamp::read(&exe).map_err(|e| format!("{}: {e}", exe.display()))?;
    Ok((exe, stamp))
}

fn server_paths(tool: &ToolId) -> Result<ServerPaths, String> {
    let state_dir = tool_state_dir(tool)?;
    ensure_state_dir(&state_dir).map_err(|e| format!("{}: {e}", state_dir.display()))?;
    ServerPaths::for_state_dir(tool, &state_dir)
        .ok_or_else(|| format!("the state directory {} cannot be read", state_dir.display()))
}

fn watch(
    tool: &ToolId,
    daemon: &HostDaemon<SocketHandler>,
    (exe, stamp): (PathBuf, InstallStamp),
    version: &'static str,
) {
    let env = |suffix: &str| std::env::var(tool.env(suffix)).ok();
    if let Some(every) = install_check_interval(env("DAEMON_INSTALL_CHECK_MS").as_deref()) {
        daemon.check_install_every(every, move || install_changed_reason(&exe, &stamp, version));
    }
    if let Some(every) = client_sweep_interval(env("DAEMON_CLIENT_SWEEP_MS").as_deref()) {
        daemon.sweep_dead_clients_every(every);
    }
}

fn wait_for_stop(tool: &ToolId, daemon: &HostDaemon<SocketHandler>, stop: &AtomicBool) {
    let reason = wait_for_stop_signal(&|| {
        if stop.load(Ordering::SeqCst) {
            return Some("stop requested");
        }
        daemon.install_change().map(|_| "install changed")
    });
    match daemon.install_change() {
        Some(change) => eprintln!("{}", install_changed_line(tool, &change)),
        None => eprintln!("{} stopping: {reason}", tool.log_prefix()),
    }
}
