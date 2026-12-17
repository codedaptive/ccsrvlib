//! Why a launcher could neither reach nor start the machine server.

use std::path::PathBuf;
use std::time::Duration;

/// Why `reach_server` ended without a connection, for the tool whose `label` names the server. Its `Display` is
/// one plain-words sentence a command prints on stderr before it exits 1 (server spec rule 44); botlink puts it
/// in the `error` of its stdout JSON instead (rule 23).
#[derive(Debug)]
pub struct ReachFailure {
    /// The tool's label (`ToolId::label`), as in "the Ting server".
    pub label: &'static str,
    pub why: ReachWhy,
}

/// What `reach_server`'s search found when it ends without a connection.
#[derive(Debug)]
pub enum ReachWhy {
    /// The state dir was created, yet it cannot be read as a directory, so it names no socket.
    NoSocketPath { state_dir: PathBuf },
    /// The state dir could not be created.
    StateDirNotCreated { state_dir: PathBuf, error: std::io::Error },
    /// A server of `theirs`, a version not older than `ours`, answers on `socket`: nothing is piped through it
    /// and it is never replaced.
    OtherVersion { socket: PathBuf, theirs: String, ours: String },
    /// A server of the older `theirs` answered on `socket` after this launcher started one.
    OlderAfterStart { socket: PathBuf, theirs: String, ours: String },
    /// The replace step refused a start: with `older_answered`, an older server answered and could not be
    /// stopped; without, none answered and a start was not allowed.
    StartRefused { state_dir: PathBuf, older_answered: bool },
    /// Starting the detached server failed.
    StartFailed { error: std::io::Error },
    /// The server was started, but none answered within `waited`; its output is in `log_file`.
    NoAnswer { log_file: PathBuf, waited: Duration },
}
