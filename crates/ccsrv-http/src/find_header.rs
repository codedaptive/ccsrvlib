//! Looking up a header field by name.

/// The value of the first field in `headers` named `name`, matched without regard to case as HTTP field names
/// are; None when there is none. Requests and responses carry their fields as the same list.
pub fn find_header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(field, _)| field.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}
