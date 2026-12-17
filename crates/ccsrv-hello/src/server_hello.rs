//! The line a server sends first on every connection.

use super::ToolId;
use serde_json::{json, Value};

/// The server's hello: its version, which a launcher must match exactly before it pipes anything through,
/// its pid, the socket it listens on, and the hello's own shape version (`protocol`, 1). On the wire the
/// version is keyed by the tool's name (`{"<name>": version, "pid": .., "socketPath": .., "protocol": ..}`).
/// A reader needs only the version and `pid`; the other two default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerHello {
    pub version: String,
    pub pid: u32,
    pub socket_path: String,
    pub protocol: u32,
}

impl ServerHello {
    /// The hello as one JSON line (no newline).
    pub fn to_line(&self, tool: &ToolId) -> String {
        let mut o = serde_json::Map::new();
        o.insert(tool.name.to_string(), json!(self.version));
        o.insert("pid".to_string(), json!(self.pid));
        o.insert("socketPath".to_string(), json!(self.socket_path));
        o.insert("protocol".to_string(), json!(self.protocol));
        Value::Object(o).to_string()
    }

    /// The hello in `line`, or None when it is not this tool's server hello.
    pub fn parse(line: &str, tool: &ToolId) -> Option<ServerHello> {
        let value: Value = serde_json::from_str(line.trim()).ok()?;
        let o = value.as_object()?;
        Some(ServerHello {
            version: o.get(tool.name)?.as_str()?.to_string(),
            pid: u32::try_from(o.get("pid")?.as_u64()?).ok()?,
            socket_path: o.get("socketPath").and_then(Value::as_str).unwrap_or_default().to_string(),
            protocol: o
                .get("protocol")
                .and_then(Value::as_u64)
                .and_then(|p| u32::try_from(p).ok())
                .unwrap_or_default(),
        })
    }
}
