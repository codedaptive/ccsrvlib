//! Whether a folder is on a local disk.

use std::path::Path;

/// Ok when `folder` (or its nearest existing ancestor) is on a local file system; Err with the file system's name
/// when it is a network or host-shared one (NFS, SMB, AFP, WebDAV, 9p, virtiofs, FUSE), where SQLite's
/// write-ahead log is unsafe.
pub fn is_local_disk(folder: &Path) -> Result<(), String> {
    let mut probe = folder.to_path_buf();
    while !probe.exists() {
        if !probe.pop() {
            return Ok(());
        }
    }
    match file_system(&probe) {
        Some(name) if is_remote(&name) => Err(name),
        _ => Ok(()),
    }
}

fn is_remote(name: &str) -> bool {
    ["nfs", "smbfs", "smb", "cifs", "smb2", "afpfs", "webdav", "9p", "virtiofs", "fuse", "osxfuse", "macfuse", "drvfs"]
        .iter()
        .any(|remote| name.eq_ignore_ascii_case(remote))
}

#[cfg(target_os = "macos")]
fn file_system(path: &Path) -> Option<String> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: a zeroed statfs is valid output storage; c is a valid NUL-terminated path.
    let mut info = unsafe { std::mem::zeroed::<libc::statfs>() };
    if unsafe { libc::statfs(c.as_ptr(), &mut info) } != 0 {
        return None;
    }
    let name: Vec<u8> = info.f_fstypename.iter().take_while(|c| **c != 0).map(|c| *c as u8).collect();
    Some(String::from_utf8_lossy(&name).into_owned())
}

#[cfg(target_os = "linux")]
fn file_system(path: &Path) -> Option<String> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: a zeroed statfs is valid output storage; c is a valid NUL-terminated path.
    let mut info = unsafe { std::mem::zeroed::<libc::statfs>() };
    if unsafe { libc::statfs(c.as_ptr(), &mut info) } != 0 {
        return None;
    }
    let name = match info.f_type as i64 {
        0x6969 => "nfs",
        0x517B => "smb",
        0xFF53_4D42 => "cifs",
        0xFE53_4D42 => "smb2",
        0x0102_1997 => "9p",
        0x6a65_6a63 => "virtiofs",
        0x6573_5546 => "fuse",
        _ => "local",
    };
    Some(name.to_string())
}

#[cfg(windows)]
fn file_system(path: &Path) -> Option<String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetVolumePathNameW};
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut root = [0u16; 512];
    // SAFETY: wide is NUL-terminated; root is a writable buffer of the stated length.
    if unsafe { GetVolumePathNameW(wide.as_ptr(), root.as_mut_ptr(), root.len() as u32) } == 0 {
        return None;
    }
    // SAFETY: root now holds a NUL-terminated volume path.
    let kind = unsafe { GetDriveTypeW(root.as_ptr()) };
    const DRIVE_REMOTE: u32 = 4;
    Some(if kind == DRIVE_REMOTE { "smb".to_string() } else { "local".to_string() })
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn file_system(_path: &Path) -> Option<String> {
    None
}
