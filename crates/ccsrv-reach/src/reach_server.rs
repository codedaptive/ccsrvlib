//! Reaching the machine server, or starting it, and saying why when neither works.

use super::reach_failure::ReachWhy;
use super::{connect_with_hello_line, server_candidates, ReachFailure, ServerConnect, SERVER_HELLO_TIMEOUT};
use ccsrv_state::ensure_state_dir;
use ccsrv_state::ServerPaths;
use ccsrv_identity::ToolId;
use ccsrv_local::LocalStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long a launcher waits for a server it started to answer, and how often it tries meanwhile (the
/// fork's `DAEMON_CONNECT_BUDGET_MS` and retry delay).
const START_BUDGET: Duration = Duration::from_secs(6);
const RETRY: Duration = Duration::from_millis(25);

/// What one round over the candidate sockets found: a connection, or the socket and version of a server
/// that answered with an older or another version.
enum Found {
    Server(LocalStream),
    Older(PathBuf, String),
    Other(PathBuf, String),
    Nothing,
}

/// A connection to the server of `state_dir`, of exactly `version`, with `hello_line` sent, or why there is
/// none. As the fork's launcher: try every candidate socket. A server of another version that is not older
/// ends the search at once: nothing is ever piped through it. When an older one answers, or none does,
/// `replace_older` is asked first (with whether an older one answered; it stops one of an older release and
/// returns whether a server may be started now); then the state dir is created, `start` called (it spawns the
/// detached server) and the sockets tried every 25 ms for up to 6 seconds.
pub fn reach_server(
    tool: &ToolId,
    state_dir: &Path,
    version: &str,
    hello_line: &str,
    replace_older: &dyn Fn(bool) -> bool,
    start: &dyn Fn(&ServerPaths) -> std::io::Result<()>,
) -> Result<LocalStream, ReachFailure> {
    reach(tool, state_dir, version, hello_line, replace_older, start).map_err(|why| ReachFailure { label: tool.label, why })
}

fn reach(
    tool: &ToolId,
    state_dir: &Path,
    version: &str,
    hello_line: &str,
    replace_older: &dyn Fn(bool) -> bool,
    start: &dyn Fn(&ServerPaths) -> std::io::Result<()>,
) -> Result<LocalStream, ReachWhy> {
    let other = |socket: PathBuf, theirs: String| ReachWhy::OtherVersion { socket, theirs, ours: version.into() };
    let older_answered = match try_all(tool, state_dir, version, hello_line) {
        Found::Server(stream) => return Ok(stream),
        Found::Other(socket, theirs) => return Err(other(socket, theirs)),
        Found::Older(..) => true,
        Found::Nothing => false,
    };
    if !replace_older(older_answered) {
        return Err(ReachWhy::StartRefused { state_dir: state_dir.into(), older_answered });
    }
    ensure_state_dir(state_dir)
        .map_err(|error| ReachWhy::StateDirNotCreated { state_dir: state_dir.into(), error })?;
    let paths = ServerPaths::for_state_dir(tool, state_dir)
        .ok_or_else(|| ReachWhy::NoSocketPath { state_dir: state_dir.into() })?;
    start(&paths).map_err(|error| ReachWhy::StartFailed { error })?;
    let deadline = Instant::now() + START_BUDGET;
    while Instant::now() < deadline {
        std::thread::sleep(RETRY);
        match try_all(tool, state_dir, version, hello_line) {
            Found::Server(stream) => return Ok(stream),
            Found::Older(socket, theirs) => {
                return Err(ReachWhy::OlderAfterStart { socket, theirs, ours: version.into() })
            }
            Found::Other(socket, theirs) => return Err(other(socket, theirs)),
            Found::Nothing => {}
        }
    }
    Err(ReachWhy::NoAnswer { log_file: paths.log_file, waited: START_BUDGET })
}

/// One round over the state dir's candidate sockets; a state dir that does not exist yet has none.
fn try_all(tool: &ToolId, state_dir: &Path, version: &str, hello_line: &str) -> Found {
    let Some(paths) = ServerPaths::for_state_dir(tool, state_dir) else {
        return Found::Nothing;
    };
    for socket in server_candidates(&paths) {
        match connect_with_hello_line(tool, &socket, version, SERVER_HELLO_TIMEOUT, hello_line) {
            ServerConnect::Connected(stream) => return Found::Server(stream),
            ServerConnect::OlderVersion(theirs) => return Found::Older(socket, theirs),
            ServerConnect::OtherVersion(theirs) => return Found::Other(socket, theirs),
            ServerConnect::Unreachable => {}
        }
    }
    Found::Nothing
}
