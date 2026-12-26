use ccsrv_hello::{stop_reply_line, stop_request_id};
use std::io::{Result, Write};
use std::sync::atomic::{AtomicBool, Ordering};

pub fn answer_stop_request(line: &str, output: &mut dyn Write, stop: &AtomicBool) -> Option<Result<()>> {
    let id = stop_request_id(line)?;
    let written = output
        .write_all(format!("{}\n", stop_reply_line(&id)).as_bytes())
        .and_then(|()| output.flush());
    stop.store(true, Ordering::SeqCst);
    Some(written)
}
