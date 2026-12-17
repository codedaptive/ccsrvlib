use ccsrv_identity::ToolId;
const TOOL: ToolId = ToolId {
    name: "ccting",
    label: "Ting",
    env_prefix: "CCTING",
};
use ccsrv_hello::{is_older_release, ServerHello};

#[test]
fn a_server_must_name_this_tool_and_a_valid_pid_but_may_omit_optional_fields() {
    let line = r#"{"ccting":"1.0","pid":17}"#;
    let hello = ServerHello::parse(line, &TOOL).unwrap();
    assert_eq!(hello.protocol, 0);
    assert!(hello.socket_path.is_empty());
    assert_eq!(ServerHello::parse(&hello.to_line(&TOOL), &TOOL), Some(hello));
    for invalid in [line.replace("ccting", "other"), line.replace("17", "4294967296")] {
        assert!(ServerHello::parse(&invalid, &TOOL).is_none());
    }
}

#[test]
fn only_a_plain_release_strictly_older_is_older() {
    assert!(is_older_release("1.2.3", "1.2.4"));
    assert!(is_older_release("1.9.9", "2.0.0"));
    assert!(is_older_release("0.10.0", "0.11.0"));
    assert!(!is_older_release("1.2.3", "1.2.3"));
    assert!(!is_older_release("1.3.0", "1.2.9"));
    // A prerelease, a build suffix or an unknown version is never older, on either side.
    assert!(!is_older_release("1.2.3-beta", "2.0.0"));
    assert!(!is_older_release("1.2.3", "2.0.0+build"));
    assert!(!is_older_release("0.0.0-unknown", "1.0.0"));
    assert!(!is_older_release("1.2", "1.3.0"));
}

#[cfg(unix)]
#[test]
fn a_non_hello_or_a_partial_line_is_returned_to_the_session() {
    use ccsrv_hello::read_client_hello;
    use std::io::{BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    for bytes in [b"ping\n".as_slice(), b"partial"] {
        let (mut client, server) = UnixStream::pair().unwrap();
        client.write_all(bytes).unwrap();
        let mut reader = BufReader::new(server);
        let (peer, back) = read_client_hello(&mut reader, Duration::from_millis(50), &|line| {
            (line == "hi\n").then_some(())
        });
        assert_eq!(peer, None);
        assert_eq!(back, bytes);
    }
}

#[cfg(unix)]
#[test]
fn only_a_matching_server_receives_the_client_hello_and_the_next_reply_stays_unread() {
    use ccsrv_hello::{exchange_hello, ServerConnect};
    use ccsrv_local::LocalStream;
    use std::io::{Read, Write};
    use std::time::Duration;

    for version in ["1.0.0", "2.0.0", "3.0.0"] {
        let (client, mut server) = LocalStream::pair().unwrap();
        writeln!(server, r#"{{"ccting":"{version}","pid":1}}"#).unwrap();
        if version == "2.0.0" {
            server.write_all(b"reply").unwrap();
        }
        let client_line = r#"{"ccting_client":1}"#;
        let result = exchange_hello(&TOOL, client, "2.0.0", Duration::from_secs(1), client_line);
        let expected = match result {
            ServerConnect::Connected(mut client) => {
                assert_eq!(version, "2.0.0");
                let mut reply = [0; 5];
                client.read_exact(&mut reply).unwrap();
                assert_eq!(&reply, b"reply");
                format!("{client_line}\n")
            }
            ServerConnect::OlderVersion(v) if v == "1.0.0" && v == version => String::new(),
            ServerConnect::OtherVersion(v) if v == "3.0.0" && v == version => String::new(),
            other => panic!("unexpected handshake for {version}: {other:?}"),
        };
        let mut received = String::new();
        server.read_to_string(&mut received).unwrap();
        assert_eq!(received, expected);
    }
}
