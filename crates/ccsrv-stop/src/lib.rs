//! Arms the process signal handlers and waits for a shutdown request.

pub mod arm_stop_signal;
#[cfg(unix)]
mod stop_signal_handler;
pub mod wait_for_stop_signal;
pub use arm_stop_signal::arm_stop_signal;
pub use wait_for_stop_signal::wait_for_stop_signal;
