use std::time::Duration;

use crate::{Drain, DrainGuard};

#[test]
fn enter_counts_live_guards_until_the_drain_starts() {
    for (stopped, calls, entered) in [(false, 1, 1), (false, 3, 3), (true, 3, 0)] {
        let drain = Drain::new();
        if stopped {
            drain.stop(Duration::ZERO, Duration::ZERO);
        }
        let guards: Vec<DrainGuard> = (0..calls).filter_map(|_| drain.enter()).collect();
        let row = format!("stopped {stopped}, calls {calls}");
        assert_eq!(drain.is_draining(), stopped, "{row}");
        assert_eq!(guards.len(), entered, "{row}");
        assert_eq!(drain.in_flight(), entered, "{row}");
        drop(guards);
        assert_eq!(drain.in_flight(), 0, "{row}");
    }
}
