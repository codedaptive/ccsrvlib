//! Resolves the state directory and the paths shared by clients and servers.

mod default_state_dir;
pub mod ensure_state_dir;
pub mod paths;
mod server_paths;
mod server_paths_for_state_dir;
pub mod state_dir;
mod state_dir_identity;
pub use default_state_dir::default_state_dir;
pub use ensure_state_dir::ensure_state_dir;
pub use server_paths::ServerPaths;
pub use state_dir::state_dir;
pub use state_dir_identity::state_dir_identity;

use ccsrv_identity::ToolId;
