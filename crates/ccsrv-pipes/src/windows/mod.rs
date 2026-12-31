//! The Windows local connection: named pipes with overlapped I/O, so a read can be bounded by a timeout or
//! woken by a shutdown from another thread, and a listener can wait for a client with a bound. Each pipe
//! handle is shared by every clone of its stream, as a socket's descriptor is.

mod create_pipe_instance;
mod local_listener;
mod local_listener_accept;
mod local_listener_bind;
mod local_stream;
mod local_stream_connect;
mod local_stream_ref_read;
mod local_stream_ref_write;
mod local_stream_shutdown;
mod local_stream_wait_for_peer_read;
mod new_event;
mod os_error_is;
mod overlapped_io;
mod pending_connect;
mod pending_connect_cancel;
mod pending_connect_connected_within;
mod pipe_shared;
use create_pipe_instance::create_pipe_instance;
use ccsrv_owner_only::{wide_name, OwnerOnlyDescriptor};
pub use local_listener::LocalListener;
pub use local_stream::LocalStream;
use new_event::new_event;
use os_error_is::os_error_is;
use overlapped_io::overlapped_io;
use pending_connect::{ConnectState, PendingConnect};
use pipe_shared::PipeShared;

/// The name of the pipe `stream` connected to: None for the server's end, which did not connect by name.
pub fn local_endpoint(stream: &LocalStream) -> Option<String> {
    stream.shared.name.as_ref().map(|p| p.display().to_string())
}
