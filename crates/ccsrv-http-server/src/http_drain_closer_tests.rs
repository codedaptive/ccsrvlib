use super::http_drain_closer::drain_response;
use ccsrv_http::find_header;
use ccsrv_identity::ToolId;

#[test]
fn drain_response_identifies_the_server_and_closes_the_connection() {
    let tool = ToolId {
        name: "sample",
        label: "Sample",
        env_prefix: "SAMPLE",
    };
    let response = drain_response(tool, 1842);
    assert_eq!(response.status, 503);
    assert_eq!(find_header(&response.headers, "Retry-After"), Some("1"));
    assert_eq!(find_header(&response.headers, "Connection"), Some("close"));
    assert_eq!(find_header(&response.headers, "Sample-Server-Pid"), Some("1842"));
}
