//! Whether a process exists.
//!
//! Uses `unsafe` once on Unix (libc's `kill` with signal 0) and four times on Windows (`OpenProcess`,
//! `GetLastError`, `GetExitCodeProcess`, `CloseHandle`), since std has no way to probe a pid it did not spawn.

/// True when a process with `pid` exists, as the fork's `isProcessAlive` (src/mcp/server-control.ts:37):
/// signal 0 probes without sending anything, and a refusal for lack of permission still means the process is
/// there. A pid of 0 is never a live one (signal 0 to it would probe this process's group).
#[cfg(unix)]
pub fn is_process_alive(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    if pid <= 0 {
        return false;
    }
    // SAFETY: kill with signal 0 performs only the existence and permission check; it sends no signal.
    let rc = unsafe { libc::kill(pid, 0) };
    rc == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// True when a process with `pid` exists, as the fork's `isProcessAlive` (src/mcp/server-control.ts:37), whose
/// `process.kill(pid, 0)` on Windows is libuv's: open the process and check that its exit code is still
/// `STILL_ACTIVE`, with access denied meaning the process exists. A pid of 0 is never a live one (it names the
/// System Idle Process, never a process this code tracks).
#[cfg(windows)]
pub fn is_process_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ACCESS_DENIED, FALSE, STILL_ACTIVE};
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    if pid == 0 {
        return false;
    }
    // SAFETY: OpenProcess takes plain integers and returns a handle we own, or null on failure.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid) };
    if handle.is_null() {
        // SAFETY: GetLastError reads this thread's last error code and touches no memory of ours.
        return unsafe { GetLastError() } == ERROR_ACCESS_DENIED;
    }
    let mut code = 0u32;
    // SAFETY: `handle` is an open process handle with query rights and `code` is a writable u32.
    let read = unsafe { GetExitCodeProcess(handle, &mut code) } != 0;
    // SAFETY: `handle` is a handle we own and close exactly once.
    unsafe { CloseHandle(handle) };
    read && code == STILL_ACTIVE as u32
}
