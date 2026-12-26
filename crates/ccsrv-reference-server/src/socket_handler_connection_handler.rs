use super::{ClientHello, SocketHandler};
use ccsrv_daemon::ConnectionHandler;
use ccsrv_ipc::LocalStream;
use ccsrv_mcp::LineHandler;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::sync::atomic::Ordering;

impl ConnectionHandler for SocketHandler {
    type Peers = ClientHello;

    fn parse_hello(&self, line: &str) -> Option<ClientHello> {
        ClientHello::parse(line, &self.session.tool)
    }

    fn serve(
        &self,
        _peers: Option<&ClientHello>,
        _heard: bool,
        mut input: Box<dyn BufRead + Send>,
        mut output: LocalStream,
    ) -> std::io::Result<()> {
        let mut bytes = Vec::new();
        while input.read_until(b'\n', &mut bytes)? > 0 {
            let line = String::from_utf8_lossy(&bytes).trim().to_string();
            bytes.clear();
            if line.is_empty() {
                continue;
            }
            let message: Value = serde_json::from_str(&line).unwrap_or_default();
            if message["method"] == "server/stop" {
                let reply = json!({"jsonrpc": "2.0", "id": message["id"], "result": {}});
                let written = write_line(&mut output, &reply.to_string());
                self.stop.store(true, Ordering::SeqCst);
                written?;
                continue;
            }
            let guard = self.session.drain.enter();
            let reply = match guard {
                Some(_) => self.session.handle_line(&line),
                None => message.get("id").map(|id| draining_reply(self.session.tool.name, id)),
            };
            if let Some(reply) = reply {
                write_line(&mut output, &reply)?;
            }
        }
        Ok(())
    }
}

fn draining_reply(name: &str, id: &Value) -> String {
    let error = json!({"code": -32000, "message": format!("{name} server is draining; call again")});
    json!({"jsonrpc": "2.0", "id": id, "error": error}).to_string()
}

fn write_line(output: &mut LocalStream, line: &str) -> std::io::Result<()> {
    output.write_all(format!("{line}\n").as_bytes())?;
    output.flush()
}
