use std::path::PathBuf;

#[derive(Debug)]
pub struct StopFailure {
    pub label: &'static str,
    pub why: StopWhy,
}

#[derive(Debug, PartialEq, Eq)]
pub enum StopWhy {
    NoStopMethod { version: String, pid: u32 },
    NotStopped { pid: u32, pid_file: PathBuf },
}
