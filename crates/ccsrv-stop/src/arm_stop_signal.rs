//! Arms the detached server's stop signals before it publishes anything a stop must remove.

/// Installs the SIGTERM and SIGINT handlers. Call it before anything a stop must remove is published (the lock,
/// the socket): from then on a SIGTERM or SIGINT is recorded instead of terminating the process, and the next
/// `wait_for_stop_signal` returns it at once. The first signal recorded restores both default actions, so a
/// repeat terminates the process.
#[cfg(unix)]
pub fn arm_stop_signal() {
    super::stop_signal_handler::install_handlers();
}

/// Does nothing: off unix there are no signal handlers to install, and `wait_for_stop_signal` ends only by a
/// requested shutdown, so the process ends by that or by being killed.
#[cfg(not(unix))]
pub fn arm_stop_signal() {}
