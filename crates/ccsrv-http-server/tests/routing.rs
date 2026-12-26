use ccsrv_identity::ToolId;
const TOOL: ToolId = ToolId {
    name: "ccting",
    label: "Ting",
    env_prefix: "CCTING",
};

use ccsrv_http::{find_header, HttpRequest, HttpResponse};
use ccsrv_http_server::{answer_http_request, start_http_listener, HttpShared};
use ccsrv_sessions::{HttpApp, LineHandler};
use std::sync::Arc;

struct App;
struct Session(String);

impl HttpApp for App {
    type Session = Session;
    fn open_session(&self, headers: &[(String, String)]) -> Session {
        Session(find_header(headers, "Scope").unwrap_or("default").into())
    }
}

impl LineHandler for Session {
    fn handle_line(&self, line: &str) -> Option<String> {
        let message: serde_json::Value = serde_json::from_str(line).unwrap();
        let id = message.get("id")?;
        Some(serde_json::json!({"id":id, "result":self.0}).to_string())
    }
}

fn server() -> HttpShared<App> {
    HttpShared {
        tool: TOOL,
        app: Arc::new(App),
        sessions: Default::default(),
        server_pid: 4242,
        drain: Default::default(),
    }
}

fn answer(
    shared: &HttpShared<App>,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> HttpResponse {
    answer_http_request(
        &HttpRequest {
            method: method.into(),
            path: path.into(),
            headers: headers.iter().map(|&(k, v)| (k.into(), v.into())).collect(),
            body: body.as_bytes().to_vec(),
        },
        shared,
    )
}

const HOST: (&str, &str) = ("Host", "LOCALHOST:1234");
const JSON: (&str, &str) = ("Content-Type", "Application/JSON; charset=utf-8");

#[test]
fn refusals_check_host_and_origin_before_path_method_and_session() {
    let shared = server();
    for (method, path, headers, status) in [
        ("GET", "/other", vec![], 400),
        ("GET", "/other", vec![("Host", "other.example")], 403),
        ("POST", "/mcp", vec![HOST, ("Origin", "null")], 403),
        (
            "POST",
            "/mcp",
            vec![HOST, ("Origin", "https://other.example")],
            403,
        ),
        ("POST", "/other", vec![HOST, ("Origin", "http://[::1]:80")], 404),
        ("GET", "/mcp", vec![HOST], 405),
        ("POST", "/mcp", vec![HOST, ("Content-Type", "text/plain")], 415),
        ("POST", "/mcp", vec![HOST, JSON], 400),
        ("DELETE", "/mcp", vec![HOST], 400),
    ] {
        let response = answer(&shared, method, path, &headers, "{}");
        assert_eq!(response.status, status, "{headers:?}");
        assert_eq!(find_header(&response.headers, "Ccting-Server-Pid"), Some("4242"));
        if status == 405 {
            assert_eq!(find_header(&response.headers, "Allow"), Some("POST, DELETE"));
        }
    }
}

#[test]
fn a_session_keeps_its_original_scope_until_delete() {
    let shared = server();
    let post = |headers: &[(&str, &str)], body: &str| answer(&shared, "POST", "/mcp", headers, body);
    let init = post(
        &[HOST, JSON, ("Scope", "read")],
        r#"{"method":"initialize","id":1}"#,
    );
    assert_eq!(init.status, 200);
    let session = (
        "Mcp-Session-Id",
        find_header(&init.headers, "Mcp-Session-Id").unwrap(),
    );
    let headers = [HOST, JSON, session, ("Scope", "write")];
    let reply = post(&headers, r#"{"id":2}"#);
    assert_eq!(
        find_header(&reply.headers, "Content-Type"),
        Some("application/json")
    );
    let parsed: serde_json::Value = serde_json::from_slice(&reply.body).unwrap();
    assert_eq!(parsed["result"], "read");
    let notification = post(&headers, r#"{"method":"notifications/initialized"}"#);
    assert_eq!(notification.status, 202);
    assert!(notification.body.is_empty());
    let delete = || answer(&shared, "DELETE", "/mcp", &[HOST, session], "");
    assert_eq!(delete().status, 200);
    assert_eq!(delete().status, 404);
    assert_eq!(post(&headers, "{}").status, 404);
}

#[test]
fn a_bad_port_record_disables_http_and_explains_the_socket_fallback() {
    let tmp = ccsrv_testkit::TempDir::new("http");
    let file = tmp.join("http-port");
    std::fs::write(&file, "bad").unwrap();
    let mut log = Vec::new();
    let listener = start_http_listener(&TOOL, &file, Arc::new(App), Default::default(), Default::default(), &mut log);
    assert!(listener.is_none());
    assert!(String::from_utf8(log)
        .unwrap()
        .contains("sessions use the socket"));
    assert_eq!(std::fs::read_to_string(file).unwrap(), "bad");
}
