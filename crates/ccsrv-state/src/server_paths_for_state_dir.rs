//! `ServerPaths::for_state_dir`.

use super::{state_dir_identity, ServerPaths, ToolId};
use std::path::{Path, PathBuf};

/// Longest `<state>/server.sock` tried. Unix socket paths have a hard limit (104 bytes on macOS, 108 on Linux);
/// the fork keeps the same margin below it.
#[cfg(unix)]
const SOCKET_PATH_LIMIT: usize = 100;

impl ServerPaths {
    /// The paths of the server of the existing state dir `dir` (None while it does not exist: it has no
    /// identity, so no server can serve it). The sockets are tried in order by the server when it binds and by
    /// a launcher when it connects, so both converge without coordination, as the fork's
    /// `getServerSocketCandidates`; `sockets_for` says which they are on each platform.
    pub fn for_state_dir(tool: &ToolId, dir: &Path) -> Option<ServerPaths> {
        let state_id = state_dir_identity(dir)?;
        let sockets = sockets_for(tool, dir, &state_id);
        Some(ServerPaths {
            state_dir: dir.to_path_buf(),
            state_id,
            pid_file: dir.join("server.pid"),
            log_file: dir.join("server.log"),
            http_port_file: dir.join("http-port"),
            sockets,
        })
    }
}

/// On unix, `<state>/server.sock` first unless its path is too long, then `<tmp>/<name>-server-<hash>.sock`,
/// the hash of the state dir's identity, for a state dir whose filesystem cannot hold a socket (FAT, some
/// network mounts).
#[cfg(unix)]
fn sockets_for(tool: &ToolId, dir: &Path, state_id: &str) -> Vec<PathBuf> {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(state_id.as_bytes());
    let hash: String = digest[..8].iter().map(|b| format!("{b:02x}")).collect();
    let tmp = std::env::temp_dir().join(format!("{}-server-{hash}.sock", tool.name));
    let in_state = dir.join("server.sock");
    if in_state.as_os_str().len() > SOCKET_PATH_LIMIT {
        vec![tmp]
    } else {
        vec![in_state, tmp]
    }
}

/// On Windows, the one named pipe of the state dir's identity (`pipe_name`), as the fork's
/// `getServerSocketCandidates` (fork src/mcp/daemon-paths.ts:113-114): a pipe name has no filesystem to fail.
#[cfg(windows)]
fn sockets_for(tool: &ToolId, _dir: &Path, state_id: &str) -> Vec<PathBuf> {
    vec![ccsrv_pipes::pipe_name(tool.name, state_id)]
}
