//! Finds a compatible server or starts one and waits for its hello, and stops a running server.

pub mod connect_with_hello_line;
pub mod reach_failure;
mod reach_failure_display;
pub mod reach_server;
mod server_candidates;
mod server_hello_timeout;
pub mod spawn_detached_server;
pub mod stop_failure;
mod stop_failure_display;
pub mod stop_server;
pub use ccsrv_hello::{read_server_hello, ServerConnect};
pub use connect_with_hello_line::connect_with_hello_line;
pub use reach_failure::{ReachFailure, ReachWhy};
pub use reach_server::reach_server;
pub use server_candidates::server_candidates;
pub use server_hello_timeout::SERVER_HELLO_TIMEOUT;
pub use spawn_detached_server::spawn_detached_server;
pub use stop_failure::{StopFailure, StopWhy};
pub use stop_server::stop_server;

#[cfg(test)]
mod stop_failure_display_tests;
