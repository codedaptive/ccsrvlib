use super::ClientHello;
use ccsrv_daemon::ToolId;

const TOOL: ToolId = ToolId { name: "refalpha", label: "refalpha", env_prefix: "REFALPHA" };

#[test]
fn to_line_writes_one_line_that_parse_reads_back() {
    let cases = [
        (ClientHello { pid: 41, host_pid: None }, r#"{"refalpha_client":1,"pid":41}"#),
        (ClientHello { pid: 41, host_pid: Some(7) }, r#"{"refalpha_client":1,"pid":41,"hostPid":7}"#),
        (ClientHello { pid: u32::MAX, host_pid: Some(0) }, r#"{"refalpha_client":1,"pid":4294967295,"hostPid":0}"#),
    ];
    for (hello, line) in cases {
        assert_eq!(hello.to_line(&TOOL), line);
        assert_eq!(ClientHello::parse(line, &TOOL), Some(hello), "{line}");
    }
}

#[test]
fn parse_refuses_every_line_that_is_not_this_tools_hello() {
    let cases = [
        ("another tool's key", r#"{"refbeta_client":1,"pid":41}"#),
        ("no key", r#"{"pid":41}"#),
        ("no pid", r#"{"refalpha_client":1}"#),
        ("a pid that is text", r#"{"refalpha_client":1,"pid":"41"}"#),
        ("a pid past u32", r#"{"refalpha_client":1,"pid":4294967296}"#),
        ("a negative pid", r#"{"refalpha_client":1,"pid":-1}"#),
        ("a host pid that is text", r#"{"refalpha_client":1,"pid":41,"hostPid":"7"}"#),
        ("not an object", r#"["refalpha_client",41]"#),
        ("not JSON", "refalpha_client"),
        ("empty", ""),
    ];
    for (case, line) in cases {
        assert_eq!(ClientHello::parse(line, &TOOL), None, "{case}");
    }
}
