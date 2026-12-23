//! Takes, updates and releases a server lock by its recorded owner.

mod acquire_server_lock;
pub mod clear_stale_server_lock;
mod lock_acquire;
mod refresh_server_lock;
mod remove_own_server_lock;
mod server_lock;
mod server_lock_decode;
mod server_lock_encode;
pub use acquire_server_lock::acquire_server_lock;
pub use clear_stale_server_lock::clear_stale_server_lock;
pub use lock_acquire::LockAcquire;
pub use refresh_server_lock::refresh_server_lock;
pub use remove_own_server_lock::remove_own_server_lock;
pub use server_lock::ServerLock;
#[cfg(test)]
mod server_lock_decode_tests;
