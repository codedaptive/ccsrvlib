//! `is_current_user`: test support, whether a SID is the current user's, for the tests that read a SID back.
//!
//! Uses `unsafe` three times: `ConvertStringSidToSidW`, `EqualSid`, and freeing the SID the conversion returns.

use super::current_user_sid;
use std::iter::once;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::ConvertStringSidToSidW;
use windows_sys::Win32::Security::{EqualSid, PSID};

/// Whether `sid` equals the SID `current_user_sid` gives; panics when that SID cannot be read or parsed.
///
/// # Safety
/// `sid` points to a valid SID for the whole call.
pub unsafe fn is_current_user(sid: PSID) -> bool {
    let user = current_user_sid().unwrap();
    let wide: Vec<u16> = user.encode_utf16().chain(once(0)).collect();
    let mut parsed = null_mut();
    // SAFETY: wide is NUL-terminated UTF-16 that outlives the call; parsed receives a SID the system allocates.
    let ok = unsafe { ConvertStringSidToSidW(wide.as_ptr(), &mut parsed) };
    assert_ne!(ok, 0, "{user} is not a SID the system parses");
    // SAFETY: sid and parsed each point to a valid SID for the call.
    let same = unsafe { EqualSid(sid, parsed) };
    // SAFETY: ConvertStringSidToSidW allocated parsed with LocalAlloc; it is freed once, here.
    unsafe { LocalFree(parsed) };
    same != 0
}
