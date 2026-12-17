//! `PendingConnect::cancel`.
//!
//! Uses `unsafe` twice: `CancelIoEx` and `GetOverlappedResult`.

use super::{ConnectState, PendingConnect};
use std::os::windows::io::AsRawHandle;
use windows_sys::Win32::Foundation::TRUE;
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult};

impl PendingConnect {
    /// Cancels a pending connect and waits until the kernel has let go of the OVERLAPPED, so it can be freed.
    /// Does nothing when no connect is pending.
    pub(super) fn cancel(&mut self) {
        if self.state != ConnectState::InFlight {
            return;
        }
        let pipe = self.pipe.as_raw_handle();
        // SAFETY: pipe is live and the OVERLAPPED is the pending connect's.
        unsafe { CancelIoEx(pipe, &*self.overlapped) };
        let mut transferred = 0u32;
        // SAFETY: waiting (TRUE) returns only once the connect has finished, cancelled or not.
        unsafe { GetOverlappedResult(pipe, &*self.overlapped, &mut transferred, TRUE) };
        self.state = ConnectState::Idle;
    }
}
