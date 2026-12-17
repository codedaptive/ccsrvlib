//! The pause the accept loops take after a poll or accept error.

use std::time::Duration;

/// Pause after poll or accept errors so repeating failures cannot spin the server.
pub const ACCEPT_RETRY: Duration = Duration::from_millis(10);
