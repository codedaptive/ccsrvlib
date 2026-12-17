//! Watches the relay parent and its host for an exit.

pub mod current_parent_pid;
pub mod parse_host_ppid;
pub mod ppid_poll;
pub mod spawn_ppid_watchdog;
pub mod supervision_lost_reason;
pub use current_parent_pid::current_parent_pid;
pub use parse_host_ppid::parse_host_ppid;
pub use ppid_poll::ppid_poll;
pub use spawn_ppid_watchdog::spawn_ppid_watchdog;
pub use supervision_lost_reason::supervision_lost_reason;
