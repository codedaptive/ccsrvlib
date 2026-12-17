//! `PendingConnect`: the pipe instance a listener is waiting on.
//!
//! Uses `unsafe` once: declaring it `Send`.

use super::new_event;
use std::io;
use std::os::windows::io::OwnedHandle;
use windows_sys::Win32::System::IO::OVERLAPPED;

/// Where the wait for a client on one instance stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ConnectState {
    /// No connect begun yet (or the last one failed).
    Idle,
    /// `ConnectNamedPipe` is pending: the kernel owns `overlapped` until it completes or is cancelled.
    InFlight,
    /// A client is connected; the instance is ready to accept.
    Connected,
}

/// The listener's current pipe instance, the event and OVERLAPPED of its connect, and how far it has got. The
/// OVERLAPPED is boxed so its address stays fixed while the kernel holds it, whatever moves the struct.
pub(super) struct PendingConnect {
    pub(super) pipe: OwnedHandle,
    pub(super) event: OwnedHandle,
    pub(super) overlapped: Box<OVERLAPPED>,
    pub(super) state: ConnectState,
}

// SAFETY: its raw pointers are the OVERLAPPED's: `hEvent`, a copy of `event`'s handle, which any thread may
// use, and the offset union's `Pointer`, which nothing here sets; the listener's mutex keeps one thread at a
// time on the instance.
unsafe impl Send for PendingConnect {}

impl PendingConnect {
    /// Waits on `pipe` with a new event; no connect begun.
    pub(super) fn new(pipe: OwnedHandle) -> io::Result<PendingConnect> {
        Ok(PendingConnect {
            pipe,
            event: new_event()?,
            overlapped: Box::default(),
            state: ConnectState::Idle,
        })
    }
}
