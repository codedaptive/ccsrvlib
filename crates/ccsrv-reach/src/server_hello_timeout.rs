//! How long a launcher waits for the server's hello.

use std::time::Duration;

/// How long one connection attempt waits for the server's hello once connected, 3 s as the fork's
/// `DAEMON_HELLO_TIMEOUT_MS`: a healthy server sends it the moment it accepts, and one whose accept loop is
/// wedged never does.
pub const SERVER_HELLO_TIMEOUT: Duration = Duration::from_secs(3);
