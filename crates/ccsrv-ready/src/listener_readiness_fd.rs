//! `ListenerReadiness` for any listener with a Unix descriptor.
//!
//! Uses `unsafe` once: libc's `poll`, since std has no bounded wait for listener readiness.

use super::ListenerReadiness;
use std::io;
use std::os::fd::AsRawFd;

impl<T: AsRawFd> ListenerReadiness for T {
    /// Polls the descriptor for input. A poll that wakes with an error condition but no input (POLLERR,
    /// POLLHUP, POLLNVAL) is an error, so the caller pauses before polling again rather than spinning.
    fn readable_within(&self, timeout_ms: i32) -> io::Result<bool> {
        let mut readiness = libc::pollfd {
            fd: self.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: readiness is one initialized pollfd, and self owns its live fd throughout the call.
        match unsafe { libc::poll(&mut readiness, 1, timeout_ms) } {
            -1 => Err(io::Error::last_os_error()),
            0 => Ok(false),
            _ if readiness.revents & libc::POLLIN != 0 => Ok(true),
            _ => Err(io::Error::other(
                "the listener woke with an error condition and no connection",
            )),
        }
    }
}
