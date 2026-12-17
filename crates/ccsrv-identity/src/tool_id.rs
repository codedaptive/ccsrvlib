//! Who a server belongs to: the names every server file, socket, pipe, hello and environment variable is
//! spelled from.

/// One tool's identity, passed in by the tool (ccsrvlib never reads its own crate name or version).
/// `name` spells the state dir (`~/.local/state/<name>`), the fallback socket and pipe
/// (`<name>-server-<hash>`), and the hello keys (`<name>` in the server hello, `<name>_client` in the
/// client hello). `label` starts each log line (`[<label> daemon]`). `env_prefix` starts each environment
/// variable (`<env_prefix>_STATE_DIR`, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolId {
    pub name: &'static str,
    pub label: &'static str,
    pub env_prefix: &'static str,
}

impl ToolId {
    /// The environment variable `<env_prefix>_<suffix>`.
    pub fn env(&self, suffix: &str) -> String {
        format!("{}_{suffix}", self.env_prefix)
    }

    /// The key a client hello is marked with: `<name>_client`.
    pub fn client_key(&self) -> String {
        format!("{}_client", self.name)
    }

    /// The HTTP header `<Name>-<suffix>`: the name with its first letter upper case (`Ccting-Server-Pid`).
    pub fn header(&self, suffix: &str) -> String {
        let mut chars = self.name.chars();
        let first = chars.next().map(|c| c.to_ascii_uppercase()).into_iter();
        format!("{}-{suffix}", first.chain(chars).collect::<String>())
    }

    /// `[<label> daemon]`, the start of every line the server logs.
    pub fn log_prefix(&self) -> String {
        format!("[{} daemon]", self.label)
    }
}
