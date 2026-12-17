//! Path spelling the state dir needs: canonical through its longest existing ancestor, so a dir is spelled the
//! same before and after it is created.

mod canonical_path;
mod canonical_with_missing_tail;
mod nearest_existing_directory;
mod resolve_path;
#[cfg(windows)]
mod strip_win32_namespace_prefix;
#[cfg(windows)]
mod strip_win32_namespace_prefix_wide;
pub use canonical_path::canonical_path;
pub use canonical_with_missing_tail::canonical_with_missing_tail;
pub use nearest_existing_directory::nearest_existing_directory;
pub use resolve_path::resolve_path;
#[cfg(windows)]
pub use strip_win32_namespace_prefix::strip_win32_namespace_prefix;
#[cfg(windows)]
pub use strip_win32_namespace_prefix_wide::strip_win32_namespace_prefix_wide;
