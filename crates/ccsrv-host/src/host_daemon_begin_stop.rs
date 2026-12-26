use super::{ConnectionHandler, HostDaemon};
use ccsrv_ready::lock_ignoring_poison;
use std::sync::atomic::Ordering;

impl<H: ConnectionHandler> HostDaemon<H> {
    pub fn begin_stop(&self) -> bool {
        let _install_change = lock_ignoring_poison(&self.install_change);
        !self.stopping.swap(true, Ordering::SeqCst)
    }
}
