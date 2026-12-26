use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::drain_serve_connection_tests::recorder;
use crate::{CloseReason, Drain, DrainEnd, DrainGuard};

#[test]
fn worker_guard_keeps_its_bound_connection_busy() {
    for (row, bound, end, closes) in [
        ("bound", true, DrainEnd::Cancelled, vec![CloseReason::Limit, CloseReason::Idle]),
        ("plain clone", false, DrainEnd::Cut, vec![CloseReason::Idle]),
    ] {
        let drain = Drain::new();
        let held: Arc<Mutex<Option<DrainGuard>>> = Arc::default();
        let (seen, record) = recorder();
        let closer_held = Arc::clone(&held);
        let closer = move |reason: CloseReason| {
            record(reason);
            if reason == CloseReason::Limit {
                let _guard = closer_held.lock().unwrap().take();
            }
        };
        let ended = drain.serve_connection(closer, || {
            let worker_drain = if bound { drain.on_this_connection() } else { drain.clone() };
            let guard = std::thread::spawn(move || worker_drain.enter()).join().unwrap();
            *held.lock().unwrap() = guard;
            drain.stop(Duration::ZERO, Duration::ZERO)
        });
        assert_eq!(ended, end, "{row}");
        assert_eq!(*seen.lock().unwrap(), closes, "{row}");
    }
}
