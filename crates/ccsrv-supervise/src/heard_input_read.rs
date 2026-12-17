//! `Read` for `HeardInput`.

use super::HeardInput;
use std::io::Read;
use std::sync::atomic::Ordering;

impl<R: Read> Read for HeardInput<R> {
    /// Reads from the input it wraps; any byte read counts as heard.
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        if n > 0 {
            self.heard.store(true, Ordering::SeqCst);
        }
        Ok(n)
    }
}
