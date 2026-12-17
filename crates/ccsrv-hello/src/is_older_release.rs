//! Comparing releases.

/// Whether `version` is a release strictly older than `than`, as the fork's `isOlderRelease`: the test a
/// launcher applies before it replaces a running server. Only plain `MAJOR.MINOR.PATCH` releases compare; a
/// prerelease, a build suffix or any other text is never older, so two installs can never take turns
/// stopping each other's server.
pub fn is_older_release(version: &str, than: &str) -> bool {
    match (parse(version), parse(than)) {
        (Some(a), Some(b)) => a < b,
        _ => false,
    }
}

fn parse(version: &str) -> Option<(u64, u64, u64)> {
    let mut parts = version.split('.');
    let mut next = || -> Option<u64> {
        let part = parts.next()?;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        part.parse().ok()
    };
    let release = (next()?, next()?, next()?);
    parts.next().is_none().then_some(release)
}
