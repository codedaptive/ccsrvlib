use super::http_drain_closer::{close_header, drain_response, Reply};
use super::{answer_http_request, write_http_response, HttpApp, HttpRequest, HttpShared};
use ccsrv_http::find_header;
use ccsrv_ready::lock_ignoring_poison;
use std::io;
use std::sync::Mutex;

pub(crate) fn answer_drained_request<A: HttpApp>(
    request: &HttpRequest,
    shared: &HttpShared<A>,
    reply: &Mutex<Reply>,
) -> io::Result<bool> {
    let guard = {
        let mut state = lock_ignoring_poison(reply);
        let Some(guard) = shared.drain.enter() else {
            write_http_response(&mut state.writer, &drain_response(shared.tool, shared.server_pid))?;
            return Ok(true);
        };
        state.in_flight = true;
        state.answered = false;
        guard
    };
    let mut response = answer_http_request(request, shared);
    let close = find_header(&request.headers, "Connection")
        .is_some_and(|value| value.split(',').any(|token| token.trim().eq_ignore_ascii_case("close")));
    if close {
        response.headers.push(close_header());
    }
    {
        let mut state = lock_ignoring_poison(reply);
        state.in_flight = false;
        if state.answered {
            return Ok(true);
        }
        let result = write_http_response(&mut state.writer, &response);
        state.answered = true;
        result?;
    }
    drop(guard);
    Ok(close || shared.drain.is_draining())
}
