//! `HTTP_SESSION_IDLE`.

use std::time::Duration;

/// How long a session no client has used lives: 24 hours. A client that ends without DELETE (it crashed, or
/// does not send one) leaves its session behind; this is long enough that a session open on an idle day is
/// still there next use, and a client that lost it is answered 404 and initializes again.
pub(super) const HTTP_SESSION_IDLE: Duration = Duration::from_secs(24 * 60 * 60);
