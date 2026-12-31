use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::drain_serve_connection::current_connection;
use crate::{CloseReason, Drain, DrainEnd};

type Seen = Arc<Mutex<Vec<CloseReason>>>;

pub(crate) fn recorder() -> (Seen, impl Fn(CloseReason) + Send + Sync + 'static) {
    let seen = Seen::default();
    let record = Arc::clone(&seen);
    (seen, move |reason| record.lock().unwrap().push(reason))
}

#[test]
fn serve_connection_attributes_the_guards_taken_inside_it() {
    for (release_inside, busy_closes) in [
        (true, vec![CloseReason::Idle]),
        (false, vec![CloseReason::Limit, CloseReason::Cut]),
    ] {
        let drain = Drain::new();
        let outside = drain.enter();
        let (busy_seen, record_busy) = recorder();
        let (idle_seen, record_idle) = recorder();
        let end = drain.serve_connection(record_busy, || {
            let inside = drain.enter();
            let (released, _held) = if release_inside {
                (inside, outside)
            } else {
                (outside, inside)
            };
            let released = Mutex::new(released);
            let release_on_idle = move |reason: CloseReason| {
                record_idle(reason);
                let _guard = released.lock().unwrap().take();
            };
            drain.serve_connection(release_on_idle, || drain.stop(Duration::ZERO, Duration::ZERO))
        });
        let row = format!("release_inside {release_inside}");
        assert_eq!(end, DrainEnd::Cut, "{row}");
        assert_eq!(*busy_seen.lock().unwrap(), busy_closes, "{row}");
        assert_eq!(*idle_seen.lock().unwrap(), [CloseReason::Idle], "{row}");
        assert_eq!(current_connection(&drain.state), None, "{row}");
    }
}
