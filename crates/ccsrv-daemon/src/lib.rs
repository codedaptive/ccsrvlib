//! The machine server a Code Chi tool runs: one per user state dir, detached from every client, holding a lock
//! in the state dir and serving each local connection (`ccsrv_ipc`) with a session of the tool's
//! (`ConnectionHandler`). A connection starts with the server hello and the optional client hello. Also the
//! state dir, the install-change watch, stop signals and the supervision backstops (`supervise`).
//! Infrastructure only: what a session does is the tool's.

pub use ccsrv_drain::{CloseReason, Drain, DrainEnd, DrainGuard};
pub use ccsrv_hello::{is_older_release, read_client_hello, ServerHello, MAX_HELLO_LINE_BYTES};
pub use ccsrv_host::*;
pub use ccsrv_identity::*;
pub use ccsrv_install::*;
pub use ccsrv_server_lock::*;
pub use ccsrv_state::*;
pub use ccsrv_stop::*;
pub use ccsrv_supervise as supervise;
