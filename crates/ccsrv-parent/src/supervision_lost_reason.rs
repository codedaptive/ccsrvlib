//! The parent-pid watchdog's decision.

/// Why this process has lost the process it serves, or None while it has not, as the fork's
/// `supervisionLostReason` (src/mcp/ppid-watchdog.ts:45-63). On POSIX the parent dying reparents this process,
/// so the current parent pid differs from `original` (captured at startup). On Windows a process is never
/// reparented and the parent pid never changes, so the original parent's liveness (`is_alive`) is checked
/// instead; pid 0 and 1 are skipped there, since neither is a real Windows parent. On either platform, the MCP
/// host named past a launcher shim (`host`) being gone is lost too. A dead original parent with an unchanged
/// parent pid is not checked on POSIX: there that happens only when a double-forked grandparent outlives the
/// reparent, which is no proof of orphaning.
pub fn supervision_lost_reason(
    original: u32,
    current: u32,
    host: Option<u32>,
    is_alive: &dyn Fn(u32) -> bool,
) -> Option<String> {
    if current != original {
        return Some(format!("ppid {original} -> {current}"));
    }
    if cfg!(windows) && original > 1 && !is_alive(original) {
        return Some(format!("parent pid {original} exited"));
    }
    match host {
        Some(host) if !is_alive(host) => Some(format!("host pid {host} exited")),
        _ => None,
    }
}
