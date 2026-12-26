mod support;

use ccsrv_host::{ConnectionHandler, Drain, DrainEnd, HostDaemon};
use ccsrv_identity::ToolId;
use ccsrv_local::LocalStream;
use ccsrv_state::ServerPaths;
use ccsrv_testkit::TempDir;
use std::io::{self, BufRead, BufReader, Write};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use support::{parse_test_hello, TestPeers};

const TOOL: ToolId = ToolId { name: "ccting", label: "Ting", env_prefix: "CCTING" };
const WAIT: Duration = Duration::from_secs(5);

struct Handler {
    drain: Drain,
    started: mpsc::Sender<()>,
    release: Arc<Mutex<mpsc::Receiver<()>>>,
}

impl ConnectionHandler for Handler {
    type Peers = TestPeers;

    fn parse_hello(&self, line: &str) -> Option<TestPeers> {
        parse_test_hello(line)
    }

    fn serve(&self, _: Option<&TestPeers>, _: bool, mut input: Box<dyn BufRead + Send>, output: LocalStream) -> io::Result<()> {
        let output = Arc::new(Mutex::new(output));
        let mut line = String::new();
        while input.read_line(&mut line)? != 0 {
            let Some(guard) = self.drain.enter() else {
                output.lock().unwrap().write_all(b"refused\n")?;
                line.clear();
                continue;
            };
            let mode = line.trim().to_owned();
            let output = output.clone();
            let release = self.release.clone();
            self.started.send(()).unwrap();
            thread::spawn(move || {
                let reply = if mode == "cancel" {
                    while !guard.is_cancelled() {
                        thread::sleep(Duration::from_millis(5));
                    }
                    "cancelled\n"
                } else {
                    let _ = release.lock().unwrap().recv();
                    "done\n"
                };
                let _ = output.lock().unwrap().write_all(reply.as_bytes());
                drop(guard);
            });
            line.clear();
        }
        Ok(())
    }
}

fn server(tag: &str) -> (TempDir, ServerPaths, HostDaemon<Handler>, Drain, mpsc::Receiver<()>, mpsc::Sender<()>) {
    let tmp = TempDir::new(tag);
    let paths = ServerPaths::for_state_dir(&TOOL, &tmp.path).unwrap();
    let drain = Drain::new();
    let (started_tx, started) = mpsc::channel();
    let (release, release_rx) = mpsc::channel();
    let handler = Handler { drain: drain.clone(), started: started_tx, release: Arc::new(Mutex::new(release_rx)) };
    let daemon = HostDaemon::<Handler>::bind(&TOOL, &paths, "1", 1).unwrap().serve(Arc::new(handler), drain.clone());
    (tmp, paths, daemon, drain, started, release)
}

fn client(daemon: &HostDaemon<Handler>) -> BufReader<LocalStream> {
    let mut stream = LocalStream::connect(&daemon.socket_path).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    writeln!(stream, "{{\"ccting_client\":1,\"pid\":{}}}", std::process::id()).unwrap();
    let mut reader = BufReader::new(stream);
    let mut hello = String::new();
    assert_ne!(reader.read_line(&mut hello).unwrap(), 0);
    assert!(ccsrv_hello::ServerHello::parse(hello.trim(), &TOOL).is_some());
    reader
}

fn line(client: &mut BufReader<LocalStream>) -> String {
    let mut result = String::new();
    client.read_line(&mut result).unwrap();
    result.trim_end().to_owned()
}

fn begin(client: &mut BufReader<LocalStream>, started: &mpsc::Receiver<()>, mode: &str) {
    writeln!(client.get_mut(), "{mode}").unwrap();
    started.recv_timeout(WAIT).unwrap();
}

fn wait_for_drain(drain: &Drain) {
    let deadline = Instant::now() + WAIT;
    while !drain.is_draining() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(drain.is_draining());
}

#[test]
fn in_flight_socket_request_finishes_during_stop() {
    let (_tmp, paths, daemon, drain, started, release) = server("drain-stop");
    let mut client = client(&daemon);
    begin(&mut client, &started, "slow");
    let stopping = thread::spawn({ let drain = drain.clone(); move || drain.stop(Duration::from_secs(10), Duration::from_secs(10)) });
    wait_for_drain(&drain);
    writeln!(client.get_mut(), "another").unwrap();
    assert_eq!(line(&mut client), "refused");
    release.send(()).unwrap();
    assert_eq!(line(&mut client), "done");
    assert_eq!(stopping.join().unwrap(), DrainEnd::Drained);
    daemon.stop();
    assert!(!paths.pid_file.exists());
    #[cfg(unix)]
    assert!(!daemon.socket_path.exists());
}

#[test]
fn in_flight_socket_request_finishes_before_replacement() {
    let (_tmp, paths, daemon, drain, started, release) = server("drain-replace");
    let mut old = client(&daemon);
    begin(&mut old, &started, "slow");
    let stopping = thread::spawn({ let drain = drain.clone(); move || drain.stop(Duration::from_secs(10), Duration::from_secs(10)) });
    wait_for_drain(&drain);
    writeln!(old.get_mut(), "another").unwrap();
    assert_eq!(line(&mut old), "refused");
    release.send(()).unwrap();
    assert_eq!(line(&mut old), "done");
    assert_eq!(stopping.join().unwrap(), DrainEnd::Drained);
    daemon.stop();
    let new_drain = Drain::new();
    let (new_started_tx, new_started) = mpsc::channel();
    let (new_release, new_rx) = mpsc::channel();
    let handler = Handler { drain: new_drain.clone(), started: new_started_tx, release: Arc::new(Mutex::new(new_rx)) };
    let replacement = HostDaemon::<Handler>::bind(&TOOL, &paths, "2", 2).unwrap().serve(Arc::new(handler), new_drain);
    let mut new_client = client(&replacement);
    begin(&mut new_client, &new_started, "slow");
    new_release.send(()).unwrap();
    assert_eq!(line(&mut new_client), "done");
    replacement.stop();
}

#[test]
fn socket_request_receives_tool_cancellation_at_limit() {
    let (_tmp, _paths, daemon, drain, started, _release) = server("drain-cancel");
    let mut client = client(&daemon);
    begin(&mut client, &started, "cancel");
    let stopping = thread::spawn(move || drain.stop(Duration::from_millis(200), Duration::from_secs(10)));
    assert_eq!(line(&mut client), "cancelled");
    assert_eq!(stopping.join().unwrap(), DrainEnd::Cancelled);
    daemon.stop();
}

#[test]
fn socket_request_ignoring_cancel_is_cut() {
    let (_tmp, paths, daemon, drain, started, release) = server("drain-cut");
    let mut client = client(&daemon);
    begin(&mut client, &started, "stubborn");
    assert_eq!(drain.stop(Duration::from_millis(200), Duration::from_millis(200)), DrainEnd::Cut);
    daemon.stop();
    assert!(!paths.pid_file.exists());
    assert_eq!(line(&mut client), "");
    release.send(()).unwrap();
}

#[test]
fn idle_socket_closes_while_another_request_is_in_flight() {
    let (_tmp, _paths, daemon, drain, started, release) = server("drain-idle");
    let mut idle = client(&daemon);
    let mut busy = client(&daemon);
    begin(&mut busy, &started, "slow");
    let stopping = thread::spawn({ let drain = drain.clone(); move || drain.stop(Duration::from_secs(10), Duration::from_secs(10)) });
    assert_eq!(line(&mut idle), "");
    release.send(()).unwrap();
    assert_eq!(line(&mut busy), "done");
    assert_eq!(stopping.join().unwrap(), DrainEnd::Drained);
    daemon.stop();
}

#[test]
fn install_change_loop_drains_the_in_flight_socket_request() {
    let (_tmp, paths, daemon, drain, started, release) = server("drain-install");
    let mut client = client(&daemon);
    begin(&mut client, &started, "slow");
    daemon.check_install_every(Duration::from_millis(20), || Some("new build".into()));
    let stopping = thread::spawn({ let drain = drain.clone(); move || {
        let deadline = Instant::now() + WAIT;
        while daemon.install_change().is_none() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(daemon.install_change().as_deref(), Some("new build"));
        let end = drain.stop(Duration::from_secs(10), Duration::from_secs(10));
        daemon.stop();
        end
    }});
    wait_for_drain(&drain);
    release.send(()).unwrap();
    assert_eq!(line(&mut client), "done");
    assert_eq!(stopping.join().unwrap(), DrainEnd::Drained);
    assert!(!paths.pid_file.exists());
}
