use super::answer_drained_request::answer_drained_request;
use super::http_drain_closer::{close_header, http_drain_closer, Reply};
use super::{read_http_request, write_http_response, HttpApp, HttpReadError, HttpResponse, HttpShared};
use ccsrv_ready::lock_ignoring_poison;
use std::io::{self, BufReader, Read};
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const DISCARD_WAIT: Duration = Duration::from_secs(1);

const DISCARD_CAP: u64 = 64 * 1024;

pub fn serve_http_connection<A: HttpApp>(stream: TcpStream, shared: &HttpShared<A>) -> io::Result<()> {
    let reply = Arc::new(Mutex::new(Reply {
        writer: stream.try_clone()?,
        in_flight: false,
        answered: false,
    }));
    let closer = http_drain_closer(reply.clone(), stream.try_clone()?, shared.tool, shared.server_pid);
    let mut reader = BufReader::new(stream);
    shared.drain.serve_connection(closer, || loop {
        let request = match read_http_request(&mut reader) {
            Ok(Some(request)) => request,
            Ok(None) => return Ok(()),
            Err(error) => {
                let response = refusal(error, shared)?;
                let mut state = lock_ignoring_poison(&reply);
                write_http_response(&mut state.writer, &response)?;
                discard_after_refusal(reader.get_ref());
                return Ok(());
            }
        };
        shared.app.touch();
        if answer_drained_request(&request, shared, &reply)? {
            return Ok(());
        }
    })
}

fn refusal<A: HttpApp>(error: HttpReadError, shared: &HttpShared<A>) -> io::Result<HttpResponse> {
    Ok(HttpResponse {
        headers: vec![
            close_header(),
            (shared.tool.header("Server-Pid"), shared.server_pid.to_string()),
        ],
        ..HttpResponse::empty(match error {
            HttpReadError::Malformed => 400,
            HttpReadError::TooLarge => 413,
            HttpReadError::LengthRequired => 411,
            HttpReadError::UnsupportedTransferEncoding => 501,
            HttpReadError::Io(error) => return Err(error),
        })
    })
}

fn discard_after_refusal(stream: &TcpStream) {
    let _ = stream.shutdown(Shutdown::Write);
    let _ = stream.set_read_timeout(Some(DISCARD_WAIT));
    let _ = io::copy(&mut stream.take(DISCARD_CAP), &mut io::sink());
}
