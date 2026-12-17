//! Binding the server socket.

use super::ToolId;
use ccsrv_local::LocalListener;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Binds the first of `candidates` that works and returns the listener with the path it bound, as the fork's
/// `bindFirstUsableSocket`. The caller holds the server lock, so a socket file left by a killed server is
/// removed before each attempt (otherwise the bind would fail on it forever). A bind that fails for any reason
/// but "address in use" moves on to the next candidate (a filesystem that cannot hold a socket reports a
/// different error on each system); "in use" means another server owns the path, and is returned at once, as
/// is the last candidate's error. The bound socket is made private to the user (0600). On Windows both the
/// removal and the mode are skipped: a named pipe has no file to remove (fork src/mcp/daemon.ts:273-282,
/// `bindServerSocket`), and `create_pipe_instance` creates every instance with the current user as its owner and
/// the only SID with an ACE (full control), so there is no mode to set afterwards.
pub fn bind_first_usable_socket(
    tool: &ToolId,
    candidates: &[PathBuf],
) -> std::io::Result<(LocalListener, PathBuf)> {
    let mut last = std::io::Error::new(ErrorKind::NotFound, "no socket candidates to bind");
    for (i, path) in candidates.iter().enumerate() {
        #[cfg(unix)]
        let _ = std::fs::remove_file(path);
        // A named pipe leaves no file behind to remove (the doc above says why).
        #[cfg(windows)]
        {}
        match LocalListener::bind(path) {
            Ok(listener) => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
                }
                // The pipe is owner-only from its creation, so there is no mode to set (the doc above says why).
                #[cfg(windows)]
                {}
                return Ok((listener, path.clone()));
            }
            Err(e) if e.kind() == ErrorKind::AddrInUse => return Err(e),
            Err(e) => {
                if let Some(next) = candidates.get(i + 1) {
                    relocating(tool, path, next, &e);
                }
                last = e;
            }
        }
    }
    Err(last)
}

fn relocating(tool: &ToolId, from: &Path, to: &Path, why: &std::io::Error) {
    eprintln!(
        "{} Socket {} unusable ({why}); relocating to {}.",
        tool.log_prefix(),
        from.display(),
        to.display()
    );
}
