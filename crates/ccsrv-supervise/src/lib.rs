//! Detects abandoned launches and processes that have stopped answering.

pub mod arm_startup_alarm;
mod heard_input;
mod heard_input_buf_read;
mod heard_input_read;
pub mod kill_wedged_process;
pub mod liveness_timeout;
pub mod spawn_liveness_watchdog;
pub mod startup_handshake_timeout;
#[cfg(not(unix))]
pub mod taskkill_process;
pub use arm_startup_alarm::arm_startup_alarm;
pub use heard_input::HeardInput;
pub use kill_wedged_process::kill_wedged_process;
pub use liveness_timeout::liveness_timeout;
pub use spawn_liveness_watchdog::spawn_liveness_watchdog;
pub use startup_handshake_timeout::startup_handshake_timeout;
#[cfg(not(unix))]
pub use taskkill_process::taskkill_process;
