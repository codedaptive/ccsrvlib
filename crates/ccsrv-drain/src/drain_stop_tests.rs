use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::drain_serve_connection_tests::recorder;
use crate::{CloseReason, Drain, DrainEnd, DrainGuard};

#[test]
fn stop_ends_by_what_is_still_in_flight() {
    for (row, holds, drops_at_limit, end, closes) in [
        (
            "nothing in flight",
            false,
            false,
            DrainEnd::Drained,
            vec![CloseReason::Idle],
        ),
        (
            "dropped at the limit",
            true,
            true,
            DrainEnd::Cancelled,
            vec![CloseReason::Limit, CloseReason::Idle],
        ),
        (
            "held past the limit",
            true,
            false,
            DrainEnd::Cut,
            vec![CloseReason::Limit, CloseReason::Cut],
        ),
    ] {
        let drain = Drain::new();
        let held: Arc<Mutex<Option<DrainGuard>>> = Arc::default();
        let (seen, record) = recorder();
        let closer_held = Arc::clone(&held);
        let closer = move |reason: CloseReason| {
            record(reason);
            if drops_at_limit && reason == CloseReason::Limit {
                let _guard = closer_held.lock().unwrap().take();
            }
        };
        let ended = drain.serve_connection(closer, || {
            if holds {
                *held.lock().unwrap() = drain.enter();
            }
            drain.stop(Duration::ZERO, Duration::ZERO)
        });
        assert_eq!(ended, end, "{row}");
        assert_eq!(*seen.lock().unwrap(), closes, "{row}");
    }
}
