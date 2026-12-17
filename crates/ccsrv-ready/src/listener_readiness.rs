//! Whether a listener has a connection to accept within a bounded wait.

/// A listener the accept loops can wait on (`listener_ready`): a Unix socket or TCP listener by its descriptor
/// on unix, a TCP listener by its socket and the local named pipe listener on Windows.
pub trait ListenerReadiness {
    /// Whether a connection is pending within `timeout_ms` milliseconds (a negative wait has no bound, as
    /// `poll`'s): Ok(false) when the wait ends with none.
    fn readable_within(&self, timeout_ms: i32) -> std::io::Result<bool>;
}
