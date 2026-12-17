//! The plain spelling of a Win32 namespace path, on its UTF-16 units.

/// Fork src/utils.ts:263-270 (stripWin32NamespacePrefix): `\\?\C:\x` and `\\.\C:\x` are `C:\x`, and
/// `\\?\UNC\host\share` is `\\host\share` (`UNC` in any case); `/` counts as a separator wherever `\` does.
/// Other namespace paths (a `\\?\Volume{...}\` name, a device) and non-namespace paths come back unchanged.
/// It works on the units rather than a string so a name that is not valid UTF-16 (an unpaired surrogate) is
/// kept exactly: every unit outside the removed prefix comes back as it went in.
pub fn strip_win32_namespace_prefix_wide(units: &[u16]) -> Vec<u16> {
    let is_sep = |u: u16| u == u16::from(b'\\') || u == u16::from(b'/');
    let [a, b, mark, c, rest @ ..] = units else {
        return units.to_vec();
    };
    let is_mark = *mark == u16::from(b'?') || *mark == u16::from(b'.');
    if !(is_sep(*a) && is_sep(*b) && is_mark && is_sep(*c)) {
        return units.to_vec();
    }
    let is_ascii_alpha = |u: u16| u8::try_from(u).is_ok_and(|b| b.is_ascii_alphabetic());
    match rest {
        [u, n, k, sep, tail @ ..] if is_sep(*sep) && is_unc([*u, *n, *k]) => {
            [u16::from(b'\\'), u16::from(b'\\')].iter().chain(tail).copied().collect()
        }
        [drive, colon, sep, ..] if is_ascii_alpha(*drive) && *colon == u16::from(b':') && is_sep(*sep) => {
            rest.to_vec()
        }
        _ => units.to_vec(),
    }
}

/// `UNC` in any ASCII case.
fn is_unc(units: [u16; 3]) -> bool {
    units
        .iter()
        .zip(b"UNC")
        .all(|(u, want)| u8::try_from(*u).is_ok_and(|b| b.eq_ignore_ascii_case(want)))
}
