//! The machine state dir when `<PREFIX>_STATE_DIR` is not set.

use super::ToolId;
use std::path::{Path, PathBuf};

/// `<xdg_state_home>/<name>` when `XDG_STATE_HOME` is set, non-empty and absolute (the XDG base directory
/// spec ignores a relative value); otherwise `<home>/.local/state/<name>`. Pure: the path is joined as given,
/// never canonicalized.
pub fn default_state_dir(tool: &ToolId, xdg_state_home: Option<&str>, home: &Path) -> PathBuf {
    match xdg_state_home.map(Path::new) {
        Some(xdg) if xdg.is_absolute() => xdg.join(tool.name),
        _ => home.join(".local/state").join(tool.name),
    }
}
