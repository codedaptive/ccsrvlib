//! The SIGTERM and SIGINT handler shared by `arm_stop_signal` (which installs it) and `wait_for_stop_signal`
//! (which reads what it recorded and restores the defaults).
//!
//! Uses `unsafe` for libc's `signal`: std cannot install handlers or restore default signal actions.

use std::sync::atomic::{AtomicI32, Ordering};

/// The signal that arrived; 0 while none has. Atomic stores are async-signal-safe.
pub(super) static RECEIVED: AtomicI32 = AtomicI32::new(0);

/// Installs `on_signal` for SIGTERM and SIGINT.
pub(super) fn install_handlers() {
    let handler = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
    // SAFETY: `on_signal` only stores to an atomic and calls `signal`, both async-signal-safe.
    unsafe {
        libc::signal(libc::SIGTERM, handler);
        libc::signal(libc::SIGINT, handler);
    }
}

/// Puts SIGTERM and SIGINT back to their default action, which terminates the process.
pub(super) fn restore_defaults() {
    // SAFETY: `signal` is async-signal-safe, including when called from `on_signal`.
    unsafe {
        libc::signal(libc::SIGTERM, libc::SIG_DFL);
        libc::signal(libc::SIGINT, libc::SIG_DFL);
    }
}

extern "C" fn on_signal(signal: libc::c_int) {
    RECEIVED.store(signal, Ordering::SeqCst);
    // Restore both actions promptly so a repeat during shutdown can terminate the process.
    restore_defaults();
}
