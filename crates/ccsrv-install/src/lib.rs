//! Detects changes to the installed executable and sets the server check intervals.

pub mod client_sweep_interval;
mod install_changed_line;
mod install_changed_reason;
mod install_check_interval;
mod install_stamp;
mod install_stamp_read;
#[cfg(test)]
mod install_changed_line_tests;
pub use client_sweep_interval::client_sweep_interval;
pub use install_changed_line::install_changed_line;
pub use install_changed_reason::install_changed_reason;
pub use install_check_interval::install_check_interval;
pub use install_stamp::InstallStamp;

use ccsrv_identity::ToolId;
