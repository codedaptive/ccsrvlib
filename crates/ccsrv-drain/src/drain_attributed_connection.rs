use crate::drain_serve_connection::current_connection;
use crate::Drain;

impl Drain {
    pub(crate) fn attributed_connection(&self) -> Option<u64> {
        self.connection.or_else(|| current_connection(&self.state))
    }
}
