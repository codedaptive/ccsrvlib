use super::answer_stop_request;
use std::io::{Error, ErrorKind, Result, Write};
use std::sync::atomic::{AtomicBool, Ordering};

struct TestOutput {
    written: Vec<u8>,
    broken: bool,
}

impl Write for TestOutput {
    fn write(&mut self, bytes: &[u8]) -> Result<usize> {
        if self.broken {
            return Err(Error::from(ErrorKind::BrokenPipe));
        }
        self.written.write(bytes)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

#[test]
fn answers_a_stop_request_and_sets_the_flag() {
    let stop_line = r#"{"jsonrpc":"2.0","id":9,"method":"server/stop"}"#;
    let list_line = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;
    let reply = "{\"jsonrpc\":\"2.0\",\"id\":9,\"result\":{}}\n";
    let rows = [
        ("stop", stop_line, false, Some(true), reply, true),
        ("other method", list_line, false, None, "", false),
        ("broken output", stop_line, true, Some(false), "", true),
    ];
    for (name, line, broken, answered_ok, expected, stopped) in rows {
        let mut output = TestOutput { written: Vec::new(), broken };
        let stop = AtomicBool::new(false);
        let answer = answer_stop_request(line, &mut output, &stop);
        assert_eq!(answer.map(|written| written.is_ok()), answered_ok, "{name}");
        assert_eq!(String::from_utf8(output.written).unwrap(), expected, "{name}");
        assert_eq!(stop.load(Ordering::SeqCst), stopped, "{name}");
    }
}
