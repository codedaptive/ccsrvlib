#![cfg(unix)]
mod support;
use ccsrv_link::{keep_link, run_proxy, DaemonRetry, ProxyLink};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::{mpsc::channel, Mutex};
use std::time::Duration;
use support::{LocalSession, SharedOut, TEST_TOOL};

/// A server on one end of a pair: answers every request with `{"from": tag}`, reports each method it sees,
/// and closes after `answers` replies.
fn fake_server(end: UnixStream, tag: &'static str, answers: usize, seen: std::sync::mpsc::Sender<Value>) {
    std::thread::spawn(move || {
        let mut writer = end.try_clone().unwrap();
        let mut left = answers;
        for line in BufReader::new(end).lines() {
            let message: Value = serde_json::from_str(&line.unwrap()).unwrap();
            let _ = seen.send(message["method"].clone());
            let reply = json!({"jsonrpc": "2.0", "id": message["id"], "result": {"from": tag}});
            writeln!(writer, "{reply}").unwrap();
            left -= 1;
            if left == 0 {
                return;
            }
        }
    });
}

#[test]
fn a_lost_server_is_tried_again_and_a_new_one_gets_the_clients_initialize() {
    let (first_proxy, first_server) = UnixStream::pair().unwrap();
    let (second_proxy, second_server) = UnixStream::pair().unwrap();
    let (first_seen, first_methods) = channel();
    let (second_seen, second_methods) = channel();
    // The first answers the forwarded initialize and one call, then goes away.
    fake_server(first_server, "first", 2, first_seen);
    fake_server(second_server, "second", 2, second_seen);
    let streams = Mutex::new(vec![second_proxy, first_proxy]);
    let connect = move || streams.lock().unwrap().pop().ok_or("none left".to_string());
    let retry = DaemonRetry {
        base: Duration::from_millis(20),
        max: Duration::from_millis(100),
    };
    let out = SharedOut::default();
    let link = ProxyLink::new(&TEST_TOOL, LocalSession, Box::new(out.clone()));
    let (proxy_in, mut client_in) = std::io::pipe().unwrap();
    let running = std::thread::spawn(move || run_proxy(link, connect, Some(retry), BufReader::new(proxy_in)));
    let init = json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}});
    let call = |id: u64| json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": "x"}});
    writeln!(client_in, "{init}\n{}", call(1)).unwrap();
    let wait = Duration::from_secs(5);
    assert_eq!(first_methods.recv_timeout(wait).unwrap(), json!("initialize"));
    assert_eq!(first_methods.recv_timeout(wait).unwrap(), json!("tools/call"));
    // The replacement is primed with the client's own initialize before anything else.
    assert_eq!(second_methods.recv_timeout(wait).unwrap(), json!("initialize"));
    writeln!(client_in, "{}", call(2)).unwrap();
    assert_eq!(second_methods.recv_timeout(wait).unwrap(), json!("tools/call"));
    let got: Vec<Value> = out
        .wait_lines(3)
        .iter()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    drop(client_in);
    running.join().unwrap().unwrap();
    assert_eq!(got[1]["result"], json!({"from": "first"}));
    assert_eq!(got[2]["result"], json!({"from": "second"}));
    assert_eq!(got.len(), 3, "{got:?}");
}

#[test]
fn failed_attempts_double_the_wait_up_to_the_cap() {
    let link = ProxyLink::new(&TEST_TOOL, LocalSession, Box::new(SharedOut::default()));
    let retry = DaemonRetry {
        base: Duration::from_millis(2),
        max: Duration::from_millis(10),
    };
    let waits = Mutex::new(Vec::new());
    keep_link(&link, &|| Err("offline".into()), Some(retry), &|delay| {
        let mut waits = waits.lock().unwrap();
        waits.push(delay.as_millis());
        if waits.len() == 5 {
            link.close();
        }
    });
    assert_eq!(waits.into_inner().unwrap(), [2, 4, 8, 10, 10]);
}
