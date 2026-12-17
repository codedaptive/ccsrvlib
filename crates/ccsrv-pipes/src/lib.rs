//! Derives a pipe name from the state directory's identity. On Windows the listener accepts local
//! clients on that pipe and each connection supports timeouts and shutdown.

mod pipe_name;
pub use pipe_name::pipe_name;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{local_endpoint, LocalListener, LocalStream};
