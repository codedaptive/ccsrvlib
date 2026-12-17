//! `PendingConnect::connected_within`.
//!
//! Uses `unsafe` five times: `ResetEvent`, `ConnectNamedPipe`, `WaitForSingleObject`, `GetOverlappedResult`,
//! and `DisconnectNamedPipe` after a failed connect.

use super::{os_error_is, ConnectState, PendingConnect};
use std::io;
use std::os::windows::io::AsRawHandle;
use windows_sys::Win32::Foundation::{
    ERROR_IO_PENDING, ERROR_PIPE_CONNECTED, FALSE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::System::Pipes::{ConnectNamedPipe, DisconnectNamedPipe};
use windows_sys::Win32::System::Threading::{ResetEvent, WaitForSingleObject};
use windows_sys::Win32::System::IO::{GetOverlappedResult, OVERLAPPED};

impl PendingConnect {
    /// Whether a client has connected to the instance within `timeout_ms` (`INFINITE` for no bound), beginning
    /// the overlapped connect if none is pending. The connect stays pending across calls until it completes,
    /// so a client that arrives between waits is not lost. A failed connect (a client that came and went before
    /// it was accepted) is the error, and the instance is disconnected so the next call begins a fresh connect.
    pub(super) fn connected_within(&mut self, timeout_ms: u32) -> io::Result<bool> {
        match self.state {
            ConnectState::Connected => return Ok(true),
            ConnectState::InFlight => {}
            ConnectState::Idle => match self.begin_connect() {
                Ok(true) => return Ok(true),
                Ok(false) => {}
                Err(error) => return Err(self.disconnect_after(error)),
            },
        }
        // SAFETY: event is a live event handle owned by self.
        match unsafe { WaitForSingleObject(self.event.as_raw_handle(), timeout_ms) } {
            WAIT_TIMEOUT => return Ok(false),
            WAIT_OBJECT_0 => {}
            _ => return Err(io::Error::last_os_error()),
        }
        let mut transferred = 0u32;
        // SAFETY: the event is set, so the connect has finished and the kernel no longer uses the OVERLAPPED.
        let done = unsafe {
            GetOverlappedResult(
                self.pipe.as_raw_handle(),
                &*self.overlapped,
                &mut transferred,
                FALSE,
            )
        };
        if done == 0 {
            return Err(self.disconnect_after(io::Error::last_os_error()));
        }
        self.state = ConnectState::Connected;
        Ok(true)
    }

    /// Begins the overlapped connect. True when a client was connected already (no completion will be
    /// signalled for it); otherwise the connect is pending.
    fn begin_connect(&mut self) -> io::Result<bool> {
        let event = self.event.as_raw_handle();
        // SAFETY: event is a live event handle owned by self; it must be clear before a new operation uses it.
        unsafe { ResetEvent(event) };
        *self.overlapped = OVERLAPPED {
            hEvent: event,
            ..Default::default()
        };
        // SAFETY: pipe is live, and the boxed OVERLAPPED stays at its address until the connect finishes: it is
        // waited for here or cancelled and waited for when the listener drops (`cancel`).
        if unsafe { ConnectNamedPipe(self.pipe.as_raw_handle(), &mut *self.overlapped) } != 0 {
            self.state = ConnectState::InFlight;
            return Ok(false);
        }
        let error = io::Error::last_os_error();
        if os_error_is(&error, ERROR_PIPE_CONNECTED) {
            self.state = ConnectState::Connected;
            return Ok(true);
        }
        if !os_error_is(&error, ERROR_IO_PENDING) {
            return Err(error);
        }
        self.state = ConnectState::InFlight;
        Ok(false)
    }

    /// Readies the instance for a new connect after `error` ended the last one, and returns the error.
    fn disconnect_after(&mut self, error: io::Error) -> io::Error {
        self.state = ConnectState::Idle;
        // SAFETY: pipe is the live server end of the instance, with no connect pending.
        unsafe { DisconnectNamedPipe(self.pipe.as_raw_handle()) };
        error
    }
}
