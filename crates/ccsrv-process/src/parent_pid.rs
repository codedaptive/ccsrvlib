//! This process's parent pid.
//!
//! Uses `unsafe` once on Unix (libc's `getppid`) and four
//! times on Windows (the Toolhelp snapshot: create it, read its first and next process entries, close it), since
//! Windows has no call that returns the parent pid directly.

/// The pid of this process's parent now, or 0 when it cannot be read. On POSIX a process whose parent dies is
/// re-parented, so the value changes then. On Windows a process is never re-parented: the value stays the
/// original parent's pid after that parent dies, which is why the parent-pid watchdog there checks the original
/// parent's liveness instead.
#[cfg(unix)]
pub fn parent_pid() -> u32 {
    // SAFETY: getppid takes no arguments, cannot fail and touches no memory of ours.
    let pid = unsafe { libc::getppid() };
    u32::try_from(pid).unwrap_or(0)
}

/// The pid of this process's parent now, or 0 when it cannot be read. On POSIX a process whose parent dies is
/// re-parented, so the value changes then. On Windows a process is never re-parented: the value stays the
/// original parent's pid after that parent dies, which is why the parent-pid watchdog there checks the original
/// parent's liveness instead. Read from a Toolhelp process snapshot: the entry whose pid is this process's.
#[cfg(windows)]
pub fn parent_pid() -> u32 {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    // SAFETY: CreateToolhelp32Snapshot takes two integers and returns a handle we own, or INVALID_HANDLE_VALUE.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return 0;
    }
    let me = std::process::id();
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..PROCESSENTRY32W::default()
    };
    let mut parent = 0;
    // SAFETY: `snapshot` is a live process snapshot and `entry` is a writable PROCESSENTRY32W with dwSize set,
    // as Process32FirstW requires.
    let mut found = unsafe { Process32FirstW(snapshot, &mut entry) } != 0;
    while found {
        if entry.th32ProcessID == me {
            parent = entry.th32ParentProcessID;
            break;
        }
        // SAFETY: as for Process32FirstW above; the same snapshot and entry.
        found = unsafe { Process32NextW(snapshot, &mut entry) } != 0;
    }
    // SAFETY: `snapshot` is a handle we own and close exactly once.
    unsafe { CloseHandle(snapshot) };
    parent
}
