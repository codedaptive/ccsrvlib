use ccsrv_http_server::{serve_http_connection, start_http_listener, Drain, DrainEnd, HttpListener, HttpShared};
use ccsrv_identity::ToolId;
use ccsrv_sessions::{HttpApp, LineHandler};
use ccsrv_testkit::TempDir;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const TOOL: ToolId = ToolId { name: "ccting", label: "Ting", env_prefix: "CCTING" };
const WAIT: Duration = Duration::from_secs(5);

struct App {
    started: mpsc::Sender<()>,
    release: Arc<Mutex<mpsc::Receiver<()>>>,
}

struct Session {
    started: mpsc::Sender<()>,
    release: Arc<Mutex<mpsc::Receiver<()>>>,
}

impl HttpApp for App {
    type Session = Session;

    fn open_session(&self, _: &[(String, String)]) -> Session {
        Session { started: self.started.clone(), release: self.release.clone() }
    }
}

impl LineHandler for Session {
    fn handle_line(&self, line: &str) -> Option<String> {
        let message: serde_json::Value = serde_json::from_str(line).unwrap();
        if message.get("slow").and_then(|v| v.as_bool()) == Some(true) {
            self.started.send(()).unwrap();
            let _ = self.release.lock().unwrap().recv();
        }
        let result = if message.get("large").and_then(|v| v.as_bool()) == Some(true) {
            "x".repeat(32 * 1024 * 1024)
        } else {
            "done".to_string()
        };
        Some(serde_json::json!({"id": message["id"], "result": result}).to_string())
    }
}

fn new_app() -> (App, mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (started_tx, started) = mpsc::channel();
    let (release, release_rx) = mpsc::channel();
    (App { started: started_tx, release: Arc::new(Mutex::new(release_rx)) }, started, release)
}

fn listener(tmp: &TempDir, app: App, drain: Drain) -> HttpListener {
    let mut log = Vec::new();
    start_http_listener(&TOOL, &tmp.join("http-port"), Arc::new(app), Default::default(), drain, &mut log).unwrap()
}

fn client(port: u16) -> BufReader<TcpStream> {
    let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    BufReader::new(stream)
}

fn post(client: &mut BufReader<TcpStream>, slow: bool, large: bool) {
    let body = format!("{{\"method\":\"initialize\",\"id\":1,\"slow\":{slow},\"large\":{large}}}");
    write!(client.get_mut(), "POST /mcp HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}", body.len(), body).unwrap();
}

fn status_line(client: &mut BufReader<TcpStream>) -> u16 {
    let mut status = String::new();
    client.read_line(&mut status).unwrap();
    status.split_whitespace().nth(1).unwrap().parse().unwrap()
}

fn response_rest(client: &mut BufReader<TcpStream>) -> (Vec<(String, String)>, String) {
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        client.read_line(&mut line).unwrap();
        if line == "\r\n" { break; }
        let (key, value) = line.trim_end().split_once(':').unwrap();
        headers.push((key.to_ascii_lowercase(), value.trim().to_owned()));
    }
    let length = headers.iter().find(|(key, _)| key == "content-length").map(|(_, value)| value.parse().unwrap()).unwrap_or(0);
    let mut body = vec![0; length];
    let result = client.read_exact(&mut body);
    assert!(result.is_ok(), "incomplete HTTP response body: {result:?}");
    (headers, String::from_utf8(body).unwrap())
}

fn response(client: &mut BufReader<TcpStream>) -> (u16, Vec<(String, String)>, String) {
    let code = status_line(client);
    let (headers, body) = response_rest(client);
    (code, headers, body)
}

fn wait_for_drain(drain: &Drain) {
    let deadline = Instant::now() + WAIT;
    while !drain.is_draining() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    assert!(drain.is_draining());
}

#[test]
fn in_flight_post_finishes_before_listener_replacement() {
    let tmp = TempDir::new("http-drain-replace");
    let drain = Drain::new();
    let (app, started, release) = new_app();
    let mut first = listener(&tmp, app, drain.clone());
    let mut request = client(first.port);
    post(&mut request, true, false);
    started.recv_timeout(WAIT).unwrap();
    let stopping = thread::spawn({ let drain = drain.clone(); move || drain.stop(Duration::from_secs(10), Duration::from_secs(10)) });
    wait_for_drain(&drain);
    release.send(()).unwrap();
    let (status, _, body) = response(&mut request);
    assert_eq!(status, 200);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&body).unwrap()["result"], "done");
    assert_eq!(stopping.join().unwrap(), DrainEnd::Drained);
    first.stop();
    let (app, _, _) = new_app();
    let mut replacement = listener(&tmp, app, Drain::new());
    assert_eq!(replacement.port, first.port);
    let mut request = client(replacement.port);
    post(&mut request, false, false);
    let (status, _, body) = response(&mut request);
    assert_eq!(status, 200);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&body).unwrap()["result"], "done");
    replacement.stop();
}

#[test]
fn slow_post_receives_retry_after_at_the_limit() {
    let tmp = TempDir::new("http-drain-limit");
    let drain = Drain::new();
    let (app, started, release) = new_app();
    let mut server = listener(&tmp, app, drain.clone());
    let mut request = client(server.port);
    post(&mut request, true, false);
    started.recv_timeout(WAIT).unwrap();
    let stopping = thread::spawn(move || drain.stop(Duration::from_millis(200), Duration::from_millis(200)));
    let (status, headers, _) = response(&mut request);
    assert_eq!(status, 503);
    assert!(headers.contains(&("retry-after".into(), "1".into())));
    assert_eq!(stopping.join().unwrap(), DrainEnd::Cut);
    server.stop();
    release.send(()).unwrap();
}

#[test]
fn response_mid_write_at_the_limit_is_read_whole() {
    let tmp = TempDir::new("http-drain-mid-write");
    let drain = Drain::new();
    let (app, _, _release) = new_app();
    let mut server = listener(&tmp, app, drain.clone());
    let mut request = client(server.port);
    request.get_ref().set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    post(&mut request, false, true);
    let status = status_line(&mut request);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || { tx.send(drain.stop(Duration::ZERO, Duration::from_secs(60))).unwrap(); });
    let (_, body) = response_rest(&mut request);
    assert_eq!(status, 200);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&body).unwrap()["result"].as_str().unwrap().len(), 32 * 1024 * 1024);
    assert_ne!(rx.recv_timeout(Duration::from_secs(60)).unwrap(), DrainEnd::Cut);
    server.stop();
}

#[test]
fn stop_returns_while_a_reply_is_stuck_on_a_client_that_stopped_reading() {
    let tmp = TempDir::new("http-drain-stuck-write");
    let drain = Drain::new();
    let (app, _, _release) = new_app();
    let mut server = listener(&tmp, app, drain.clone());
    let mut request = client(server.port);
    post(&mut request, false, true);
    assert_eq!(status_line(&mut request), 200);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || { tx.send(drain.stop(Duration::ZERO, Duration::ZERO)).unwrap(); });
    assert_eq!(rx.recv_timeout(WAIT).unwrap(), DrainEnd::Cut);
    server.stop();
}

#[test]
fn server_exits_while_a_refused_client_never_reads_and_a_handler_is_stuck() {
    let tmp = TempDir::new("http-drain-refused-client");
    let drain = Drain::new();
    let (app, started, release) = new_app();
    let mut server = listener(&tmp, app, drain.clone());
    let mut a = client(server.port);
    write!(a.get_mut(), "NOT-HTTP\r\n\r\n").unwrap();
    assert_eq!(status_line(&mut a), 400);
    let mut c = client(server.port);
    post(&mut c, true, false);
    started.recv_timeout(WAIT).unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || { tx.send(drain.stop(Duration::ZERO, Duration::ZERO)).unwrap(); });
    assert_eq!(rx.recv_timeout(WAIT).unwrap(), DrainEnd::Cut);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || { server.stop(); tx.send(()).unwrap(); });
    assert!(rx.recv_timeout(WAIT).is_ok());
    drop(release);
    drop(a);
    drop(c);
}

#[test]
fn post_during_drain_is_refused_with_retry_after() {
    let drain = Drain::new();
    assert_eq!(drain.stop(Duration::ZERO, Duration::ZERO), DrainEnd::Drained);
    let (app, _, _release) = new_app();
    let shared = HttpShared { tool: TOOL, app: Arc::new(app), sessions: Default::default(), server_pid: std::process::id(), drain };
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let mut request = client(listener.local_addr().unwrap().port());
    let (stream, _) = listener.accept().unwrap();
    post(&mut request, false, false);
    let serving = thread::spawn(move || serve_http_connection(stream, &shared));
    let (status, headers, _) = response(&mut request);
    assert_eq!(status, 503);
    assert!(headers.contains(&("retry-after".into(), "1".into())));
    serving.join().unwrap().unwrap();
}

#[test]
fn idle_http_keep_alive_closes_at_drain_start() {
    let tmp = TempDir::new("http-drain-idle");
    let drain = Drain::new();
    let (app, _, _release) = new_app();
    let mut server = listener(&tmp, app, drain.clone());
    let mut request = client(server.port);
    post(&mut request, false, false);
    assert_eq!(response(&mut request).0, 200);
    assert_eq!(drain.stop(Duration::from_secs(10), Duration::from_secs(10)), DrainEnd::Drained);
    assert_eq!(request.read(&mut [0]).unwrap(), 0);
    server.stop();
}
