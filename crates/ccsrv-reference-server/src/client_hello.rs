#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientHello {
    pub pid: u32,
    pub host_pid: Option<u32>,
}
