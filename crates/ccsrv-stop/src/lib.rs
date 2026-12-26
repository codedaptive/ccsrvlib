//! Arms the process signal handlers, answers a client's server/stop request and waits for a shutdown request.

pub mod answer_stop_request;
#[cfg(test)]
mod answer_stop_request_tests;
pub mod arm_stop_signal;
#[cfg(unix)]
mod stop_signal_handler;
pub mod wait_for_stop_signal;
pub use answer_stop_request::answer_stop_request;
pub use arm_stop_signal::arm_stop_signal;
pub use wait_for_stop_signal::wait_for_stop_signal;
