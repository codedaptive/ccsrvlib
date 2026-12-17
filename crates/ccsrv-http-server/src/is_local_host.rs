//! Whether a `Host` value names this machine.

/// True when `host` (a `Host` header value, or the authority of an origin) is `127.0.0.1`, `localhost` (in any
/// case) or `[::1]`, with or without `:<port>`; false for every other name, so a request a browser was tricked
/// into sending under another name (DNS rebinding) is refused.
pub fn is_local_host(host: &str) -> bool {
    let (name, port) = match host.strip_prefix("[::1]") {
        Some(rest) => ("[::1]", rest),
        None => host.find(':').map_or((host, ""), |at| host.split_at(at)),
    };
    (port.is_empty()
        || port.strip_prefix(':').is_some_and(|digits| {
            !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && digits.parse::<u16>().is_ok()
        }))
        && (name == "127.0.0.1" || name == "[::1]" || name.eq_ignore_ascii_case("localhost"))
}
