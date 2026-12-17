//! Waits for a pending connection and checks whether the server is stopping.

mod accept_retry;
mod listener_readiness;
#[cfg(unix)]
mod listener_readiness_fd;
#[cfg(windows)]
mod listener_readiness_tcp;
mod listener_ready;
mod lock_ignoring_poison;
pub use accept_retry::ACCEPT_RETRY;
pub use listener_readiness::ListenerReadiness;
pub use listener_ready::listener_ready;
pub use lock_ignoring_poison::lock_ignoring_poison;
