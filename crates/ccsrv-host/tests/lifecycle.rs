#![cfg(unix)]
//! Serving a connection and taking or releasing the server lock.

mod support;

use ::ccsrv_testkit::TempDir;
use ccsrv_host::{serve_connection, DaemonStartError, HostDaemon};
use ccsrv_identity::ToolId;
use ccsrv_state::ServerPaths;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use support::{parse_test_hello, TestPeers};

struct EchoHandler;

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
        let mut line = String::new();
        while input.read_line(&mut line)? > 0 {
            output.write_all(line.as_bytes())?;
            line.clear();
        }
        Ok(())
    }
}

const TOOL: ToolId = ToolId {
    name: "ccting",
    label: "Ting",
    env_prefix: "CCTING",
};

#[test]
fn a_session_receives_the_peers_and_only_the_lines_after_the_hello() {
    let (mut client, stream) = UnixStream::pair().unwrap();
    client
        .write_all(b"{\"ccting_client\":1,\"pid\":17}\nsay this\n")
        .unwrap();
    client.shutdown(std::net::Shutdown::Write).unwrap();
    let seen = std::cell::Cell::new(None);
    serve_connection(
        stream,
        &EchoHandler,
        "server hello",
        &|peers| seen.set(peers.map(|p| p.pid)),
        false,
    )
    .unwrap();
    assert_eq!(seen.get(), Some(17));
    let lines = BufReader::new(client)
        .lines()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(lines, ["server hello", "say this"]);
}

#[test]
fn another_servers_record_prevents_a_bind_and_is_left_alone() {
    let tmp = TempDir::new("held");
    let paths = ServerPaths::for_state_dir(&TOOL, &tmp.path).unwrap();
    let record = ccsrv_server_lock::ServerLock {
        pid: std::process::id(),
        version: "1".into(),
        socket_path: paths.sockets[0].display().to_string(),
        started_at: 1,
        state_dir: tmp.path.display().to_string(),
        state_id: paths.state_id.clone(),
    };
    std::fs::write(&paths.pid_file, record.encode()).unwrap();
    let result = HostDaemon::<EchoHandler>::bind(&TOOL, &paths, "2", 2);
    assert!(matches!(result, Err(DaemonStartError::LockHeld {existing: Some(holder),..}) if holder==record));
    assert_eq!(std::fs::read_to_string(paths.pid_file).unwrap(), record.encode());
}

#[test]
fn a_failed_bind_releases_the_lock_and_a_fallback_is_published() {
    use ccsrv_server_lock::ServerLock;
    use std::os::unix::fs::PermissionsExt;
    let tmp = TempDir::new("bind");
    let mut paths = ServerPaths::for_state_dir(&TOOL, &tmp.path).unwrap();
    paths.sockets = vec![tmp.join("missing/server.sock")];
    assert!(HostDaemon::<EchoHandler>::bind(&TOOL, &paths, "1", 0).is_err());
    assert!(!paths.pid_file.exists());
    let fallback = tmp.join("b.sock");
    paths.sockets.push(fallback.clone());
    let result = HostDaemon::<EchoHandler>::bind(&TOOL, &paths, "1", 1);
    let server = result.unwrap().serve(std::sync::Arc::new(EchoHandler), ccsrv_host::Drain::new());
    let record = ServerLock::decode(&std::fs::read_to_string(&paths.pid_file).unwrap()).unwrap();
    assert_eq!(record.socket_path, fallback.to_str().unwrap());
    assert_eq!(fallback.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    let mut client = UnixStream::connect(&fallback).unwrap();
    client
        .set_read_timeout(Some(std::time::Duration::from_secs(3)))
        .unwrap();
    assert_eq!(
        ccsrv_local::local_endpoint(&client),
        Some(fallback.display().to_string())
    );
    client.write_all(b"ping\n").unwrap();
    let mut lines = BufReader::new(client).lines();
    let hello = ccsrv_hello::ServerHello::parse(&lines.next().unwrap().unwrap(), &TOOL).unwrap();
    assert_eq!(hello.pid, record.pid);
    assert_eq!(lines.next().unwrap().unwrap(), "ping");
    std::fs::remove_file(fallback).unwrap();
    server.stop(std::time::Duration::from_secs(3));
    assert!(!paths.pid_file.exists());
}

#[test]
fn a_sweep_closes_only_clients_whose_launcher_or_host_exited() {
    use ccsrv_host::{reap_dead_clients, ClientEntry};
    use std::collections::HashMap;
    use std::io::Read;
    use std::sync::Mutex;
    use support::TestPeers;

    let mut clients = HashMap::new();
    let mut ends = Vec::new();
    let peers = |pid, host_pid| Some(TestPeers { pid, host_pid });
    for (id, peers) in [
        (1, peers(8, None)),
        (2, peers(1, Some(8))),
        (3, peers(1, None)),
        (4, None),
    ] {
        let (stream, other) = UnixStream::pair().unwrap();
        other
            .set_read_timeout(Some(std::time::Duration::from_secs(1)))
            .unwrap();
        clients.insert(id, ClientEntry { stream, peers });
        ends.push(other);
    }
    let clients = Mutex::new(clients);
    assert_eq!(reap_dead_clients(&TOOL, &clients, &|pid| pid != 8), 2);
    let remaining = clients.into_inner().unwrap();
    assert!(remaining.contains_key(&3) && remaining.contains_key(&4));
    for end in &mut ends[..2] {
        assert_eq!(end.read(&mut [0]).unwrap(), 0);
    }
}
