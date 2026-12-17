use ccsrv_ready::lock_ignoring_poison;
use std::sync::{Arc, Mutex};

#[test]
fn lock_ignoring_poison_returns_the_value_of_a_poisoned_mutex() {
    let m = Arc::new(Mutex::new(7));
    let held = m.clone();
    let _ = std::thread::spawn(move || {
        let _guard = held.lock();
        panic!("poison the lock");
    })
    .join();
    assert!(m.is_poisoned());
    assert_eq!(*lock_ignoring_poison(&m), 7);
}
