//! `current_user_sid`: the SID of the user this process runs as.
//!
//! Uses `unsafe` eight times: `OpenProcessToken` and taking ownership of its handle; `GetTokenInformation` twice
//! (the size, then the data) and reading the `TOKEN_USER` it wrote; `ConvertSidToStringSidW`, reading the string
//! it returns, and freeing that string.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::{null_mut, slice_from_raw_parts};
use windows_sys::core::PWSTR;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::{GetTokenInformation, TokenUser, PSID, TOKEN_QUERY, TOKEN_USER};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// The process token's user SID in string form (`S-1-5-21-…`). The token's user, not its owner: under an
/// elevated token the owner can be BUILTIN\Administrators, which the same user's non-elevated client is not.
pub fn current_user_sid() -> io::Result<String> {
    let mut raw = null_mut();
    // SAFETY: GetCurrentProcess is a pseudo-handle valid for the call; raw receives the opened token's handle.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut raw) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: raw is the fresh, valid token handle the call opened, which nothing else owns.
    let token = unsafe { OwnedHandle::from_raw_handle(raw) };
    let mut size = 0;
    // SAFETY: a null buffer of length 0 asks only for the size, written to size; the call then reports failure.
    unsafe { GetTokenInformation(token.as_raw_handle(), TokenUser, null_mut(), 0, &mut size) };
    if size == 0 {
        return Err(io::Error::last_os_error());
    }
    // u64 elements align the buffer for TOKEN_USER, which holds a pointer.
    let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
    // SAFETY: buffer is writable for size bytes (rounded up to whole u64s) and outlives the call.
    if unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            buffer.as_mut_ptr().cast(),
            size,
            &mut size,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call wrote a TOKEN_USER at the start of buffer, which is aligned for it; its SID points into
    // buffer, which lives until sid_string returns.
    let sid = unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    sid_string(sid)
}

/// `sid` in string form.
fn sid_string(sid: PSID) -> io::Result<String> {
    let mut wide: PWSTR = null_mut();
    // SAFETY: sid is a valid SID for the call; wide receives a NUL-terminated string the system allocates.
    if unsafe { ConvertSidToStringSidW(sid, &mut wide) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: wide is NUL-terminated, so every unit up to the NUL is readable; it is read before it is freed.
    let text = unsafe {
        let len = (0..).take_while(|&i| *wide.add(i) != 0).count();
        String::from_utf16_lossy(&*slice_from_raw_parts(wide, len))
    };
    // SAFETY: ConvertSidToStringSidW allocated wide with LocalAlloc; it is freed once, here.
    unsafe { LocalFree(wide.cast()) };
    Ok(text)
}
