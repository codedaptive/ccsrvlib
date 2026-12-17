//! Test fixtures for ccsrvlib's own tests: a temporary folder removed on drop, and a pid no process has.

mod temp_dir;
mod test_pids;
pub use temp_dir::TempDir;
pub use test_pids::dead_pid;
