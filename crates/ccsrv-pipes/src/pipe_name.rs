//! `pipe_name`: the Windows server's pipe for one state dir.

use sha2::{Digest, Sha256};
use std::path::PathBuf;

/// `\\.\pipe\<tool>-server-<hash>`, the hash being the first 8 bytes of the SHA-256 of the state dir's
/// identity in hex, as the fork's (src/mcp/daemon-paths.ts:66-70 and :112-114). The identity is hashed without
/// a verbatim prefix: Rust's canonical paths carry one (`\\?\c:\...`, `\\?\unc\server\share`) and the fork's
/// `realpathSync.native` does not (src/extensions/host/server/state-dir.ts:134-136), so
/// `\\?\unc\` becomes `\\` and a leading `\\?\` is dropped. The identity is already lower case, hence the lower-case `unc`.
pub fn pipe_name(tool: &str, state_id: &str) -> PathBuf {
    let id = match state_id.strip_prefix(r"\\?\unc\") {
        Some(share) => format!(r"\\{share}"),
        None => state_id
            .strip_prefix(r"\\?\")
            .unwrap_or(state_id)
            .to_string(),
    };
    let digest = Sha256::digest(id.as_bytes());
    let hash: String = digest[..8].iter().map(|b| format!("{b:02x}")).collect();
    PathBuf::from(format!(r"\\.\pipe\{tool}-server-{hash}"))
}
