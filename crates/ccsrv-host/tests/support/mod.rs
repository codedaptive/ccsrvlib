//! A client hello for the tests: `{"ccting_client":1,"pid":..,"hostPid":..}`, parsed by `parse_test_hello`.

use ccsrv_host::ClientPids;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TestPeers {
    pub pid: u32,
    pub host_pid: Option<u32>,
}

impl ClientPids for TestPeers {
    fn pid(&self) -> u32 {
        self.pid
    }
    fn host_pid(&self) -> Option<u32> {
        self.host_pid
    }
}

/// The peers in `line` when it is a test client hello.
pub(crate) fn parse_test_hello(line: &str) -> Option<TestPeers> {
    let value: Value = serde_json::from_str(line.trim()).ok()?;
    let o = value.as_object()?;
    if o.get("ccting_client").and_then(Value::as_f64) != Some(1.0) {
        return None;
    }
    Some(TestPeers {
        pid: u32::try_from(o.get("pid")?.as_u64()?).ok()?,
        host_pid: o
            .get("hostPid")
            .and_then(Value::as_u64)
            .and_then(|p| u32::try_from(p).ok()),
    })
}

/// A handler for the tests: reads test hellos and answers each input line with itself.
pub(crate) struct EchoHandler;

impl ccsrv_host::ConnectionHandler for EchoHandler {
    type Peers = TestPeers;

    fn parse_hello(&self, line: &str) -> Option<TestPeers> {
        parse_test_hello(line)
    }

    fn serve(
        &self,
        _peers: Option<&TestPeers>,
        _heard: bool,
        mut input: Box<dyn std::io::BufRead + Send>,
        mut output: ccsrv_local::LocalStream,
    ) -> std::io::Result<()> {
        use std::io::Write;
        let mut line = String::new();
        while input.read_line(&mut line)? > 0 {
            output.write_all(line.as_bytes())?;
            line.clear();
        }
        Ok(())
    }
}
