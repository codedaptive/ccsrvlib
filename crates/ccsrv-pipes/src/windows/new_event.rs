//! `new_event`: the event an overlapped operation signals.
//!
//! Uses `unsafe` twice: `CreateEventW`, and taking ownership of the handle it returns.

use std::io;
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use std::ptr::null;
use windows_sys::Win32::Foundation::{FALSE, TRUE};
use windows_sys::Win32::System::Threading::CreateEventW;

/// A manual-reset event, not signalled: overlapped I/O sets it when the operation completes, and leaves it set
/// so a later wait still sees the completion.
pub(super) fn new_event() -> io::Result<OwnedHandle> {
    // SAFETY: null attributes and name ask for an unnamed event with the default security descriptor.
    let event = unsafe { CreateEventW(null(), TRUE, FALSE, null()) };
    if event.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: event is a fresh, valid handle nothing else owns.
    Ok(unsafe { OwnedHandle::from_raw_handle(event) })
}
