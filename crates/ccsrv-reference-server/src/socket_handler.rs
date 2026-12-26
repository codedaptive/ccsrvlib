use super::Session;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

pub struct SocketHandler {
    pub session: Session,
    pub stop: Arc<AtomicBool>,
}
