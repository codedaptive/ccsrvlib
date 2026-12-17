use ccsrv_identity::ToolId;
use ccsrv_sessions::LineHandler;
use serde_json::{json, Value};
use std::io::Write;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const TEST_TOOL: ToolId = ToolId {
    name: "ccting",
    label: "Ting",
    env_prefix: "CCTING",
};

#[derive(Clone, Default)]
pub struct SharedOut(pub Arc<Mutex<Vec<u8>>>);

impl Write for SharedOut {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl SharedOut {
    pub fn lines(&self) -> Vec<String> {
        let text = String::from_utf8(self.0.lock().unwrap().clone()).unwrap();
        text.lines().map(String::from).collect()
    }

    /// Waits up to 3 s for at least `n` lines and returns them.
    pub fn wait_lines(&self, n: usize) -> Vec<String> {
        let deadline = Instant::now() + Duration::from_secs(3);
        while self.lines().len() < n && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        self.lines()
    }
}

/// A local session with no tools: answers `initialize` (server name `ccting`), `tools/list` (none) and the
/// other methods the proxy answers itself with an empty result.
pub struct LocalSession;

impl LineHandler for LocalSession {
    fn handle_line(&self, line: &str) -> Option<String> {
        let message: Value = serde_json::from_str(line).ok()?;
        let id = message.get("id")?.clone();
        let result = match message.get("method").and_then(Value::as_str) {
            Some("initialize") => {
                json!({"protocolVersion": "2025-11-25", "capabilities": {}, "serverInfo": {"name": "ccting", "version": "test"}})
            }
            Some("tools/list") => json!({"tools": []}),
            _ => json!({}),
        };
        Some(json!({"jsonrpc": "2.0", "id": id, "result": result}).to_string())
    }
}
