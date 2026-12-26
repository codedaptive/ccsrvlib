//! Binds a single server, serves local connections and joins its threads on shutdown.

mod accept_connections;
mod accepting;
mod bind_first_usable_socket;
mod bound_server;
mod bound_server_serve;
mod client_entry;
mod close_gently;
mod connection_handler;
mod daemon_start_error;
mod daemon_start_error_display;
mod host_daemon;
mod host_daemon_bind;
mod host_daemon_clients;
mod host_daemon_stop;
mod peer_is_dead;
mod reap_dead_clients;
mod serve_connection;
pub use accept_connections::accept_connections;
pub use accepting::Accepting;
pub use bind_first_usable_socket::bind_first_usable_socket;
pub use bound_server::BoundServer;
pub use ccsrv_drain::{CloseReason, Drain, DrainEnd, DrainGuard};
pub use client_entry::ClientEntry;
pub use connection_handler::{ClientPids, ConnectionHandler};
pub use daemon_start_error::DaemonStartError;
pub use host_daemon::HostDaemon;
pub use peer_is_dead::peer_is_dead;
pub use reap_dead_clients::reap_dead_clients;
pub use serve_connection::serve_connection;

use ccsrv_hello::{read_client_hello, ServerHello};
use ccsrv_identity::ToolId;
use ccsrv_server_lock::{
    acquire_server_lock, refresh_server_lock, remove_own_server_lock, LockAcquire, ServerLock,
};
use ccsrv_state::ServerPaths;
use close_gently::close_gently;
