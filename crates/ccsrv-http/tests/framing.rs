use ccsrv_http::{read_http_request, read_http_response, write_http_response, HttpReadError, HttpResponse};
use std::io::ErrorKind;

#[test]
fn a_keep_alive_request_leaves_the_next_request_intact() {
    let mut input =
        b"POST /mcp?x=1 HTTP/1.1\r\nContent-Length: 2\r\n\r\n{}DELETE /b HTTP/1.1\r\n\r\n".as_slice();
    let post = read_http_request(&mut input).unwrap().unwrap();
    assert_eq!(post.path, "/mcp");
    assert_eq!(post.body, b"{}");
    let delete = read_http_request(&mut input).unwrap().unwrap();
    assert_eq!(delete.method, "DELETE");
    assert!(read_http_request(&mut input).unwrap().is_none());
}

#[test]
fn invalid_or_unbounded_framing_is_refused_before_dispatch() {
    use HttpReadError::*;
    let read = |headers: &str| {
        let message = format!("POST /mcp HTTP/1.1\r\n{headers}\r\n");
        read_http_request(&mut message.as_bytes()).unwrap_err()
    };
    assert!(matches!(read(""), LengthRequired));
    assert!(matches!(
        read("Transfer-Encoding: chunked\r\n"),
        UnsupportedTransferEncoding
    ));
    for fields in [
        "Content-Length: 8388609\r\n".into(),
        "X: a\r\n".repeat(101),
        format!("X: {}\r\n", "a".repeat(65536)),
    ] {
        assert!(matches!(read(&fields), TooLarge));
    }
    for fields in [
        "Content-Length: 2\r\n",
        "Content-Length: 0\r\nContent-Length: 1\r\n",
        "Bad field\r\n",
        "Content-Length: -1\r\n",
    ] {
        assert!(matches!(read(fields), Malformed), "{fields:?}");
    }
}

#[test]
fn replies_keep_their_headers_and_count_bytes_on_the_wire() {
    let mut output = Vec::new();
    let reply = HttpResponse {
        status: 200,
        headers: vec![("X".into(), "one".into()), ("Y".into(), "two".into())],
        body: "é".as_bytes().to_vec(),
    };
    write_http_response(&mut output, &reply).unwrap();
    assert_eq!(
        output,
        "HTTP/1.1 200 OK\r\nX: one\r\nY: two\r\nContent-Length: 2\r\n\r\né".as_bytes()
    );
    let mut input = output.as_slice();
    let parsed = read_http_response(&mut input).unwrap();
    assert_eq!(parsed.body, reply.body);
    assert_eq!(parsed.status, reply.status);
    assert!(
        matches!(read_http_response(&mut input),Err(HttpReadError::Io(e)) if e.kind()==ErrorKind::UnexpectedEof)
    );
    assert!(matches!(
        read_http_response(&mut b"HTTP/1.1 20 OK\r\n\r\n".as_slice()),
        Err(HttpReadError::Malformed)
    ));
}

#[test]
fn the_first_recorded_port_wins_and_invalid_records_are_never_replaced() {
    use ccsrv_http::{read_http_port, record_http_port};
    let tmp = ccsrv_testkit::TempDir::new("port");
    let file = tmp.join("http-port");
    assert_eq!(read_http_port(&file).unwrap(), None);
    assert_eq!(record_http_port(&file, 4242).unwrap(), 4242);
    assert_eq!(record_http_port(&file, 7777).unwrap(), 4242);
    assert_eq!(std::fs::read_dir(&tmp.path).unwrap().count(), 1);
    for invalid in ["0", "65536", "not a port"] {
        std::fs::write(&file, invalid).unwrap();
        assert_eq!(
            record_http_port(&file, 7777).unwrap_err().kind(),
            ErrorKind::InvalidData
        );
        assert_eq!(std::fs::read_to_string(&file).unwrap(), invalid);
    }
}
