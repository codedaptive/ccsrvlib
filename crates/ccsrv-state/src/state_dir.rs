//! Where the machine server keeps its socket, lock and log.

use super::paths::canonical_with_missing_tail;
use super::{default_state_dir, ToolId};
use std::path::{Path, PathBuf};

/// The state dir for a raw `<PREFIX>_STATE_DIR` value, `XDG_STATE_HOME` and the user's home directory: the
/// variable when set and non-empty, which must be absolute (a relative one would name a different state dir, and
/// so a different server, in every working directory, so it is refused, never resolved); otherwise
/// `default_state_dir`. An absolute `XDG_STATE_HOME` needs no home directory. The path is canonical through its
/// longest existing ancestor, so it is spelled the same before and after the directory is created. Creates nothing.
pub fn state_dir(
    tool: &ToolId,
    raw: Option<&str>,
    xdg_state_home: Option<&str>,
    home: Option<&Path>,
) -> Result<PathBuf, String> {
    let var = tool.env("STATE_DIR");
    let name = tool.name;
    match raw {
        Some(raw) if !raw.is_empty() => {
            if !Path::new(raw).is_absolute() {
                return Err(format!(
                    "{var} must be an absolute path (it is {}); set it to an absolute path, or \
                     unset it to use $XDG_STATE_HOME/{name} or ~/.local/state/{name}.",
                    serde_json::Value::String(raw.to_string())
                ));
            }
            Ok(canonical_with_missing_tail(Path::new(raw)))
        }
        _ => match home {
            Some(home) => Ok(canonical_with_missing_tail(&default_state_dir(tool, xdg_state_home, home))),
            // With no home, an empty one stands in: the default comes back absolute only when it came from
            // `XDG_STATE_HOME`.
            None => Some(default_state_dir(tool, xdg_state_home, Path::new("")))
                .filter(|dir| dir.is_absolute())
                .map(|dir| canonical_with_missing_tail(&dir))
                .ok_or_else(|| format!("Cannot find the home directory for ~/.local/state/{name}; set {var}.")),
        },
    }
}
