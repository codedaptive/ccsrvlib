mod support;
use ccsrv_link::{run_proxy, ProxyLink};
use support::{LocalSession, SharedOut, TEST_TOOL};

use serde_json::{json, Value};
#[cfg(unix)]
use std::io::{BufRead, Cursor};
use std::io::{BufReader, Write};
#[cfg(unix)]
use std::os::unix::net::UnixStream;

#[cfg(unix)]
use std::sync::Mutex;

#[cfg(unix)]
fn lines(items: &[Value]) -> Cursor<String> {
    Cursor::new(items.iter().map(|v| format!("{v}\n")).collect())
}

fn parsed(out: &[String]) -> Vec<Value> {
    out.iter().map(|l| serde_json::from_str(l).unwrap()).collect()
}

#[cfg(unix)]
#[test]
fn the_handshake_is_local_calls_go_to_the_server_and_its_initialize_reply_is_dropped() {
    let (proxy_end, server_end) = UnixStream::pair().unwrap();
    let server = std::thread::spawn(move || {
        let mut writer = server_end.try_clone().unwrap();
        let mut seen = Vec::new();
        for line in BufReader::new(server_end).lines() {
            let message: Value = serde_json::from_str(&line.unwrap()).unwrap();
            seen.push(message["method"].clone());
            writeln!(
                writer,
                "{}",
                json!({"jsonrpc": "2.0", "id": message["id"], "result": {"from": "server"}})
            )
            .unwrap();
        }
        seen
    });
    let out = SharedOut::default();
    let link = ProxyLink::new(&TEST_TOOL, LocalSession, Box::new(out.clone()));
    let input = lines(&[
        json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}}),
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "server/discover"}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "x"}}),
    ]);
    // The client keeps its stdin open until its call is answered; a Cursor would end at once.
    let (proxy_in, mut client_in) = std::io::pipe().unwrap();
    let running = std::thread::spawn(move || {
        let slot = Mutex::new(Some(proxy_end));
        let connect = move || slot.lock().unwrap().take().ok_or("taken".to_string());
        run_proxy(link, connect, None, BufReader::new(proxy_in))
    });
    client_in.write_all(input.get_ref().as_bytes()).unwrap();
    let got = parsed(&out.wait_lines(4));
    drop(client_in);
    running.join().unwrap().unwrap();
    assert_eq!(got[0]["result"]["serverInfo"]["name"], json!("ccting"));
    assert_eq!(got[1]["result"]["tools"], json!([]));
    assert_eq!(got[2]["error"]["code"], json!(-32601));
    assert_eq!(
        got[3],
        json!({"jsonrpc": "2.0", "id": 3, "result": {"from": "server"}})
    );
    assert_eq!(got.len(), 4, "{got:?}");
    assert_eq!(server.join().unwrap(), [json!("initialize"), json!("tools/call")]);
}

#[test]
fn with_no_server_each_call_is_answered_with_why_the_server_cannot_be_reached() {
    let out = SharedOut::default();
    let link = ProxyLink::new(&TEST_TOOL, LocalSession, Box::new(out.clone()));
    let (proxy_in, mut client_in) = std::io::pipe().unwrap();
    let connect = || Err("cannot reach or start the Ting server: test.".into());
    let running = std::thread::spawn(move || run_proxy(link, connect, None, BufReader::new(proxy_in)));
    for line in [
        json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "explore"}}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "ccting/releaseProject", "params": {"root": "/r"}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    ] {
        writeln!(client_in, "{line}").unwrap();
    }
    let got = parsed(&out.wait_lines(3));
    drop(client_in);
    running.join().unwrap().unwrap();
    let why = json!({"code": -32603, "message": "cannot reach or start the Ting server: test."});
    assert_eq!(
        got,
        [
            json!({"jsonrpc": "2.0", "id": 1, "result": {}}),
            json!({"jsonrpc": "2.0", "id": 2, "error": why}),
            json!({"jsonrpc": "2.0", "id": 3, "error": why}),
        ]
    );
}

#[cfg(unix)]
#[test]
fn a_server_lost_mid_call_has_the_call_answered_with_the_lost_connection() {
    let (proxy_end, server_end) = UnixStream::pair().unwrap();
    let out = SharedOut::default();
    let link = ProxyLink::new(&TEST_TOOL, LocalSession, Box::new(out.clone()));
    let (proxy_in, mut client_in) = std::io::pipe().unwrap();
    let running = std::thread::spawn(move || {
        let slot = Mutex::new(Some(proxy_end));
        let connect = move || slot.lock().unwrap().take().ok_or("taken".to_string());
        run_proxy(link, connect, None, BufReader::new(proxy_in))
    });
    writeln!(
        client_in,
        "{}",
        json!({"jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": {"name": "x"}})
    )
    .unwrap();
    // The server reads the call and dies without answering.
    let mut seen = String::new();
    BufReader::new(server_end.try_clone().unwrap())
        .read_line(&mut seen)
        .unwrap();
    assert!(seen.contains("\"id\":9"), "{seen}");
    drop(server_end);
    let got = parsed(&out.wait_lines(1));
    drop(client_in);
    running.join().unwrap().unwrap();
    let lost = "the connection to the Ting server closed (it stopped or crashed).";
    assert_eq!(
        got,
        [json!({"jsonrpc": "2.0", "id": 9, "error": {"code": -32603, "message": lost}})]
    );
}
