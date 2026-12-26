use super::http_drain_closer::{close_header, drain_response, http_drain_closer, Reply};
use super::{answer_http_request, read_http_request, write_http_response};
use super::{HttpApp, HttpReadError, HttpResponse, HttpShared};
use ccsrv_http::find_header;
use ccsrv_ready::lock_ignoring_poison;
use std::io::{self, BufReader, Read};
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How long each read of a refused connection waits for more client bytes; a read that hears nothing in that
/// time ends the drain and the connection closes. Closing a socket with unread bytes makes macOS and Linux
/// send a reset, which can destroy the refusal before the client reads it; a client that is still sending its
/// body is mid-send, so a short wait catches the rest of it.
const DRAIN_WAIT: Duration = Duration::from_secs(1);

/// The most client bytes a refused connection reads and discards before it closes: enough for the body a
/// refused request is likely still sending. It bounds the bytes, not the time: `DRAIN_WAIT` applies to each
/// read and there is no total deadline, so a client that sends a few bytes under `DRAIN_WAIT` apart holds
/// the thread until it stops, closes or reaches the cap.
const DRAIN_CAP: u64 = 64 * 1024;

pub fn serve_http_connection<A: HttpApp>(stream: TcpStream, shared: &HttpShared<A>) -> io::Result<()> {
    let reply = Arc::new(Mutex::new(Reply {
        writer: stream.try_clone()?,
        in_flight: false,
        answered: false,
    }));
    let mut reader = BufReader::new(stream);
    let closer = http_drain_closer(reply.clone(), shared.tool, shared.server_pid);
    shared.drain.serve_connection(closer, || loop {
        let request = match read_http_request(&mut reader) {
            Ok(Some(request)) => request,
            Ok(None) => return Ok(()),
            Err(error) => {
                write_http_response(&mut lock_ignoring_poison(&reply).writer, &refusal(error, shared)?)?;
                close_after_refusal(reader.get_ref());
                return Ok(());
            }
        };
        shared.app.touch();
        let guard = {
            let mut state = lock_ignoring_poison(&reply);
            let Some(guard) = shared.drain.enter() else {
                return write_http_response(
                    &mut state.writer,
                    &drain_response(shared.tool, shared.server_pid),
                );
            };
            state.in_flight = true;
            state.answered = false;
            guard
        };
        let mut response = answer_http_request(&request, shared);
        let close = find_header(&request.headers, "Connection")
            .is_some_and(|value| value.split(',').any(|token| token.trim().eq_ignore_ascii_case("close")));
        if close {
            response.headers.push(close_header());
        }
        {
            let mut state = lock_ignoring_poison(&reply);
            state.in_flight = false;
            if state.answered {
                return Ok(());
            }
            let result = write_http_response(&mut state.writer, &response);
            state.answered = true;
            result?;
        }
        drop(guard);
        if close || shared.drain.is_draining() {
            return Ok(());
        }
    })
}

/// The response to a request that could not be read, or the I/O error that stopped it.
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

/// Shuts the write side after a refusal and discards what the client still sends; the connection is
/// closing whatever happens, so errors here change nothing and are not reported.
fn close_after_refusal(stream: &TcpStream) {
    let _ = stream.shutdown(Shutdown::Write);
    let _ = stream.set_read_timeout(Some(DRAIN_WAIT));
    let _ = io::copy(&mut stream.take(DRAIN_CAP), &mut io::sink());
}
