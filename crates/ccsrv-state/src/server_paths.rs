//! The rendezvous files of one state dir's server.

use std::path::PathBuf;

/// Where the server of one state dir listens, locks, logs and records its HTTP port
/// (`ServerPaths::for_state_dir`). Nothing here depends on a project: the server answers for any project a
/// session names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerPaths {
    /// The canonical state dir.
    pub state_dir: PathBuf,
    /// Its identity (`state_dir_identity`), as written in the lock.
    pub state_id: String,
    /// `<state>/server.pid`: the lock, holding the server's `ServerLock` record.
    pub pid_file: PathBuf,
    /// `<state>/server.log`: the detached server's stdout and stderr.
    pub log_file: PathBuf,
    /// `<state>/http-port`: the port the server serves MCP over HTTP on, recorded once. The server records the
    /// port it binds on its first start when none is recorded; an existing record is used as it is. Spec item 20
    /// lets whichever needs the port first record it: install records it too, through `pick_free_port`. Botlink
    /// and `<program> daemon` read it.
    pub http_port_file: PathBuf,
    /// The socket paths to bind and to connect, most preferred first.
    pub sockets: Vec<PathBuf>,
}
