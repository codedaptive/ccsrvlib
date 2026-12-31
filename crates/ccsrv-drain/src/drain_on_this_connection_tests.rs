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

#[test]
fn bound_connection_wins_over_nested_current_connection() {
    let drain = Drain::new();
    let held: Arc<Mutex<Option<DrainGuard>>> = Arc::default();
    let (seen_a, record_a) = recorder();
    let (seen_b, record_b) = recorder();
    let closer_held = Arc::clone(&held);
    let closer_a = move |reason: CloseReason| {
        record_a(reason);
        if reason == CloseReason::Limit {
            let _guard = closer_held.lock().unwrap().take();
        }
    };
    let ended = std::thread::spawn(move || {
        drain.serve_connection(closer_a, || {
            let bound = drain.on_this_connection();
            drain.serve_connection(record_b, || {
                *held.lock().unwrap() = Some(bound.enter().unwrap());
                drain.stop(Duration::ZERO, Duration::ZERO)
            })
        })
    })
    .join()
    .unwrap();

    assert_eq!(ended, DrainEnd::Cancelled);
    assert_eq!(*seen_a.lock().unwrap(), [CloseReason::Limit, CloseReason::Idle]);
    assert_eq!(*seen_b.lock().unwrap(), [CloseReason::Idle]);
}
