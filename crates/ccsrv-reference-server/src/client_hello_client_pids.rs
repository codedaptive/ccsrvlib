use super::ClientHello;
use ccsrv_daemon::ClientPids;

impl ClientPids for ClientHello {
    fn pid(&self) -> u32 {
        self.pid
    }

    fn host_pid(&self) -> Option<u32> {
        self.host_pid
    }
}
