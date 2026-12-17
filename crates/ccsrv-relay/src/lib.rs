//! The relay an MCP host spawns for a tool: it finds or starts the tool's machine server, checks it runs this
//! version, answers the handshake itself, pipes every other message to it, answers each call with an error
//! saying why while no server serves the session, and ends with its host (stdin closed, or the parent-pid
//! watchdog). Its search for the server (`reach_server`) also serves a tool's control client, which is told
//! why when it fails (`ReachFailure`). Infrastructure only: the local session and the hello are the tool's.

pub use ccsrv_link::*;
pub use ccsrv_parent::*;
pub use ccsrv_reach::*;
