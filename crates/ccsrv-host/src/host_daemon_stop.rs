use super::{ConnectionHandler, HostDaemon};
use std::time::Duration;

impl<H: ConnectionHandler> HostDaemon<H> {
    pub fn stop(&self, close_wait: Duration) {
        if self.begin_stop() {
            self.close_clients(close_wait);
            self.finish_stop();
        }
    }
}
