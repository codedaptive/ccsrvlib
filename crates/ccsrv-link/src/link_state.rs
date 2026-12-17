//! The state behind `ProxyLink`'s lock.

use ccsrv_local::LocalStream;
use serde_json::Value;
use std::sync::mpsc::Sender;

/// Where the proxy's connection to the server stands.
pub(super) enum LinkStatus {
    /// Still finding or starting the server: client lines wait in `pending`.
    Connecting,
    /// Attached to the server on this stream: client lines go to it through the sender, whose writer thread
    /// does the writing, so a server that reads slowly never blocks the link's lock.
    Ready(LocalStream, Sender<String>),
    /// No server (none came up, another version answered, or the connection was lost): each request is
    /// answered with an error carrying `LinkState::why`.
    Failed,
}

/// The proxy's mutable state: the link, the client lines waiting for it, the id and line of the client's
/// `initialize` (the server's reply to the forwarded copy is not passed on: the client already has the
/// proxy's; a server attached later is sent the line first), the requests sent to the server and not yet
/// answered, answered with the error if the server goes away, and whether the client has gone.
pub(super) struct LinkState {
    pub(super) status: LinkStatus,
    pub(super) pending: Vec<String>,
    pub(super) init_id: Option<Value>,
    pub(super) inflight: Vec<(Value, String)>,
    pub(super) init_line: Option<String>,
    /// The offline worker's queue: lines answered without a server go through it, sent under this lock, so
    /// they are answered in the order they arrived, whichever thread routed them.
    pub(super) offline: Sender<String>,
    /// Why no server serves the session, in plain words: the last reason `fail` was given, and the message of
    /// every error answered while the link is failed.
    pub(super) why: String,
    pub(super) closed: bool,
}
