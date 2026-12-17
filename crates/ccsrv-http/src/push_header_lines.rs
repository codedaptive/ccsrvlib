//! Writing header fields into a message head.

/// Appends each of `headers` to `head` as a `name: value\r\n` line, in order.
pub(super) fn push_header_lines(head: &mut String, headers: &[(String, String)]) {
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
}
