use super::ClientHello;
use ccsrv_daemon::ToolId;
use serde_json::json;

impl ClientHello {
    pub fn to_line(&self, tool: &ToolId) -> String {
        let mut hello = json!({ (tool.client_key()): 1, "pid": self.pid });
        if let Some(host_pid) = self.host_pid {
            hello["hostPid"] = json!(host_pid);
        }
        hello.to_string()
    }
}
