use super::Session;
use ccsrv_mcp::HttpApp;

impl HttpApp for Session {
    type Session = Session;

    fn open_session(&self, _headers: &[(String, String)]) -> Session {
        self.clone()
    }
}
