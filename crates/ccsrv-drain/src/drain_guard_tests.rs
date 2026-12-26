use std::time::Duration;

use crate::Drain;

#[test]
fn is_cancelled_once_stop_reaches_the_limit() {
    let drain = Drain::new();
    let guard = drain.enter().unwrap();
    assert!(!guard.is_cancelled());
    drain.stop(Duration::ZERO, Duration::ZERO);
    assert!(guard.is_cancelled());
}
