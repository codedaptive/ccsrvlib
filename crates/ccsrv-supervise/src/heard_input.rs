//! A session's input that remembers it has been spoken to.

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

/// The input `arm_startup_alarm` returns: reads as `inner` does, and sets `heard` at the first byte, which
/// disarms the alarm for good.
pub struct HeardInput<R> {
    pub(super) inner: R,
    pub(super) heard: Arc<AtomicBool>,
}
