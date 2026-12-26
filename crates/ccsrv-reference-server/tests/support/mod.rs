#![allow(dead_code)]

use ccsrv_daemon::ToolId;
use ccsrv_ipc::LocalStream;
use ccsrv_mcp::{http_exchange, read_http_port, HttpRequest, HttpResponse};
use ccsrv_reference_server::ClientHello;
use ccsrv_relay::reach_server;
use serde_json::{json, Value};
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const TIMEOUT: Duration = Duration::from_secs(60);

pub fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_ccsrv-reference-server"))
}

pub fn probe_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_ccsrv-reference-server-probe"))
}

#[derive(Clone)]
pub struct Environment {
    pub home: PathBuf,
    pub state: PathBuf,
    pub xdg: Option<PathBuf>,
    pub extra: Vec<(String, String)>,
}

impl Environment {
    pub fn command(&self, exe: &Path, tool: &ToolId, action: &str) -> Command {
        let mut command = Command::new(exe);
        command.arg(tool.name).arg(action).env("HOME", &self.home)
            .env_remove(tool.env("HOST_PPID"));
        if let Some(xdg) = &self.xdg {
            command.env("XDG_STATE_HOME", xdg)
                .env_remove("REFALPHA_STATE_DIR")
                .env_remove("REFBETA_STATE_DIR");
        } else {
            command.env_remove("XDG_STATE_HOME").env(tool.env("STATE_DIR"), &self.state);
        }
        command.envs(self.extra.iter().map(|(key, value)| (key, value)));
        command
    }
}

pub struct Server {
    pub exe: PathBuf,
    pub tool: ToolId,
    pub env: Environment,
    pub child: Arc<Mutex<Option<Child>>>,
}

impl Server {
    pub fn new(exe: &Path, tool: ToolId, env: &Environment) -> Self {
        Self { exe: exe.to_path_buf(), tool, env: env.clone(), child: Arc::new(Mutex::new(None)) }
    }

    pub fn stop(&self) {
        let status = self.env.command(&self.exe, &self.tool, "stop")
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
            .status().unwrap();
        assert!(status.success(), "stop failed: {status}");
    }

    pub fn pid(&self) -> u32 {
        self.child.lock().unwrap().as_ref().unwrap().id()
    }

    pub fn wait(&self) {
        assert!(self.child.lock().unwrap().as_mut().unwrap().wait().unwrap().success());
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.env.command(&self.exe, &self.tool, "stop")
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        let mut slot = self.child.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(child) = slot.as_mut() {
            if !matches!(child.try_wait(), Ok(Some(_))) {
                let _ = child.kill();
            }
            let _ = child.wait();
        }
        let _ = self.env.command(&self.exe, &self.tool, "stop")
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}

pub fn reach(tool: ToolId, exe: &Path, version: &str, env: &Environment) -> (BufReader<LocalStream>, Server) {
    let server = Server::new(exe, tool, env);
    let child = Arc::clone(&server.child);
    let start = |paths: &ccsrv_daemon::ServerPaths| {
        let log = OpenOptions::new().create(true).append(true).open(&paths.log_file)?;
        let process = env.command(exe, &tool, "serve").stdin(Stdio::null())
            .stdout(Stdio::from(log.try_clone()?)).stderr(Stdio::from(log)).spawn()?;
        *child.lock().unwrap() = Some(process);
        let child = Arc::clone(&child);
        std::thread::spawn(move || loop {
            let finished = {
                let mut slot = child.lock().unwrap();
                match slot.as_mut() {
                    Some(process) => !matches!(process.try_wait(), Ok(None)),
                    None => true,
                }
            };
            if finished { break; }
            std::thread::sleep(Duration::from_millis(10));
        });
        Ok(())
    };
    let hello = ClientHello { pid: std::process::id(), host_pid: None }.to_line(&tool);
    let stream = reach_server(&tool, &env.state, version, &hello, &|_| true, &start).unwrap();
    stream.set_read_timeout(Some(TIMEOUT)).unwrap();
    (BufReader::new(stream), server)
}

pub fn send(stream: &mut BufReader<LocalStream>, id: u32, method: &str, params: Value) {
    writeln!(stream.get_mut(), "{}", json!({"jsonrpc":"2.0", "id":id, "method":method, "params":params})).unwrap();
    stream.get_mut().flush().unwrap();
}

pub fn reply(stream: &mut BufReader<LocalStream>) -> Value {
    let mut line = String::new();
    assert_ne!(stream.read_line(&mut line).unwrap(), 0);
    serde_json::from_str(&line).unwrap()
}

pub fn call(stream: &mut BufReader<LocalStream>, id: u32, method: &str, params: Value) -> Value {
    send(stream, id, method, params);
    reply(stream)
}

pub fn tool_text(reply: &Value) -> Value {
    serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}

pub fn http_post(port: u16, session: Option<&str>, body: &Value) -> HttpResponse {
    let mut headers = vec![("Content-Type".into(), "application/json".into())];
    if let Some(session) = session {
        headers.push(("Mcp-Session-Id".into(), session.into()));
    }
    http_exchange(port, &HttpRequest {
        method: "POST".into(), path: "/mcp".into(), headers, body: body.to_string().into_bytes(),
    }, Some(TIMEOUT)).unwrap()
}

pub fn read_port(state: &Path) -> u16 {
    read_http_port(&state.join("http-port")).unwrap().unwrap()
}
