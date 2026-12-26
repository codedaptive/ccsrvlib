//! `LocalStream::wait_for_peer_read` on Windows.
//!
//! Uses `unsafe` once: `FlushFileBuffers`, on a helper thread that shares the pipe handle.

use super::LocalStream;
use std::os::windows::io::AsRawHandle;
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Instant;
use windows_sys::Win32::Storage::FileSystem::FlushFileBuffers;

impl LocalStream {
    pub fn wait_for_peer_read(&self, deadline: Instant) -> bool {
        if !self.shared.server_end {
            return true;
        }
        let shared = Arc::clone(&self.shared);
        let (sender, receiver) = mpsc::channel();
        let helper = thread::Builder::new().spawn(move || {
            // SAFETY: shared owns the handle and lives until this closure ends, so the handle stays
            // open for the whole call.
            let flushed = unsafe { FlushFileBuffers(shared.handle.as_raw_handle()) };
            let _ = sender.send(flushed != 0);
        });
        helper.is_ok()
            && receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) == Ok(true)
    }
}
