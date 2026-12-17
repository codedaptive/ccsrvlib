use ccsrv_stop::{arm_stop_signal, wait_for_stop_signal};

// Signal dispositions are process-wide. Keep both paths in this binary's only test.
#[test]
fn the_wait_returns_the_requested_reason_or_an_already_received_signal() {
    arm_stop_signal();
    assert_eq!(
        wait_for_stop_signal(&|| Some("install changed")),
        "install changed"
    );
    #[cfg(unix)]
    {
        assert_defaults();
        arm_stop_signal();
        // SAFETY: the signal goes to this test thread after its handler is installed.
        assert_eq!(unsafe { libc::raise(libc::SIGTERM) }, 0);
        assert_eq!(wait_for_stop_signal(&|| Some("unexpected fallback")), "SIGTERM");
        assert_defaults();
    }
}

#[cfg(unix)]
fn assert_defaults() {
    for signal in [libc::SIGINT, libc::SIGTERM] {
        let mut action = std::mem::MaybeUninit::<libc::sigaction>::uninit();
        // SAFETY: a null action queries the disposition and success initializes the output.
        unsafe {
            assert_eq!(libc::sigaction(signal, std::ptr::null(), action.as_mut_ptr()), 0);
            assert_eq!(action.assume_init().sa_sigaction, libc::SIG_DFL);
        }
    }
}
