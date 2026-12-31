use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::{CloseReason, Drain, DrainEnd};

fn before_stop() -> Vec<Option<Duration>> {
    vec![Drain::new().cancel_grace()]
}

fn after_stop() -> Vec<Option<Duration>> {
    let drain = Drain::new();
    drain.stop(Duration::ZERO, Duration::from_millis(250));
    vec![drain.cancel_grace()]
}

fn seen_by_a_closer_during_stop() -> Vec<Option<Duration>> {
    let drain = Drain::new();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let held = Arc::new(Mutex::new(None));
    let (record, observed, release) = (Arc::clone(&seen), drain.clone(), Arc::clone(&held));
    let close = move |reason: CloseReason| {
        if matches!(reason, CloseReason::Limit) {
            record.lock().unwrap().push(observed.cancel_grace());
            release.lock().unwrap().take();
        }
    };
    let end = drain.serve_connection(close, || {
        *held.lock().unwrap() = drain.enter();
        drain.stop(Duration::ZERO, Duration::from_secs(40))
    });
    assert_eq!(end, DrainEnd::Cancelled);
    let graces = seen.lock().unwrap();
    graces.clone()
}

#[test]
fn cancel_grace_is_the_one_passed_to_stop() {
    for (row, observed, expected) in [
        ("before stop", before_stop(), None),
        ("after stop", after_stop(), Some(Duration::from_millis(250))),
        (
            "during stop",
            seen_by_a_closer_during_stop(),
            Some(Duration::from_secs(40)),
        ),
    ] {
        assert_eq!(observed, [expected], "{row}");
    }
}
