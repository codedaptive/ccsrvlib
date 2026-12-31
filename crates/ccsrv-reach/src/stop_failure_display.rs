use super::{StopFailure, StopWhy};
use std::fmt;

impl fmt::Display for StopFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot stop the {} server: ", self.label)?;
        match &self.why {
            StopWhy::NoStopMethod { version, pid } => write!(
                f,
                "version {version} (pid {pid}) does not answer server/stop; stop it with that release's own stop command."
            ),
            StopWhy::NoReply { pid } => write!(f, "it (pid {pid}) did not answer server/stop by the deadline."),
            StopWhy::NotStopped { pid, pid_file } => write!(
                f,
                "it (pid {pid}) answered server/stop but had not stopped by the deadline; {} still names it or the process is still running.",
                pid_file.display()
            ),
        }
    }
}
