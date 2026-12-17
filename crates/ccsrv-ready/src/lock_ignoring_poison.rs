//! Locking a mutex whatever a panicking holder left behind.

use std::sync::{Mutex, MutexGuard};

/// The guard of `m`, taken even when a thread panicked while holding it: the maps the accept loops guard
/// stay usable after one connection thread panics, so a poisoned lock never stops the server accepting.
pub fn lock_ignoring_poison<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
