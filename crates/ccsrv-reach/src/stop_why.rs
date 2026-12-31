use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub enum StopWhy {
    NoStopMethod { version: String, pid: u32 },
    NoReply { pid: u32 },
    NotStopped { pid: u32, pid_file: PathBuf },
}
