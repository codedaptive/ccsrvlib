//! `BufRead` for `HeardInput`.

use super::HeardInput;
use std::io::BufRead;
use std::sync::atomic::Ordering;

impl<R: BufRead> BufRead for HeardInput<R> {
    /// The input's buffer; a non-empty one counts as heard.
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        let buf = self.inner.fill_buf()?;
        if !buf.is_empty() {
            self.heard.store(true, Ordering::SeqCst);
        }
        Ok(buf)
    }

    fn consume(&mut self, amount: usize) {
        self.inner.consume(amount);
    }
}
