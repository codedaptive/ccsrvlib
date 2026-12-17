//! `ServerLock::encode`.

use super::ServerLock;

impl ServerLock {
    /// The lock file's text: the record as indented JSON and a newline, readable when a person `cat`s it.
    pub fn encode(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).unwrap_or_default();
        text.push('\n');
        text
    }
}
