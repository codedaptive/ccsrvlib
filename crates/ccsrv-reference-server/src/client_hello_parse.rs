use super::ClientHello;
use ccsrv_daemon::ToolId;
use serde_json::Value;

impl ClientHello {
    pub fn parse(line: &str, tool: &ToolId) -> Option<ClientHello> {
        let hello: Value = serde_json::from_str(line).ok()?;
        hello.get(tool.client_key())?;
        let host_pid = match hello.get("hostPid") {
            Some(value) => Some(pid_of(value)?),
            None => None,
        };
        Some(ClientHello { pid: pid_of(hello.get("pid")?)?, host_pid })
    }
}

fn pid_of(value: &Value) -> Option<u32> {
    u32::try_from(value.as_u64()?).ok()
}
