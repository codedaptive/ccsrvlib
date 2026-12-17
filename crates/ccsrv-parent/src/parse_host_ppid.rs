//! Reading `CCTING_HOST_PPID`.

/// The host pid in a raw `CCTING_HOST_PPID`, or None when unset or not a whole number above 1 (0 is
/// unknown and 1 is init, which would mean the host is already gone), as the fork's `parseHostPpid`.
pub fn parse_host_ppid(raw: Option<&str>) -> Option<u32> {
    raw?.trim().parse::<u32>().ok().filter(|pid| *pid > 1)
}
