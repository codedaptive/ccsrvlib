//! `ReachFailure` as text.

use super::reach_failure::{ReachFailure, ReachWhy};
use std::fmt;

impl fmt::Display for ReachFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot reach or start the {} server: ", self.label)?;
        match &self.why {
            ReachWhy::NoSocketPath { state_dir } => write!(
                f,
                "the state directory {} cannot be read, so it names no socket to connect to.",
                state_dir.display()
            ),
            ReachWhy::StateDirNotCreated { state_dir, error } => write!(
                f,
                "the state directory {} cannot be created ({error}).",
                state_dir.display()
            ),
            ReachWhy::OtherVersion { socket, theirs, ours } => write!(
                f,
                "a server of version {theirs} answers on {}, and this is version {ours}.",
                socket.display()
            ),
            ReachWhy::OlderAfterStart { socket, theirs, ours } => write!(
                f,
                "an older server, of version {theirs}, answered on {} after this version ({ours}) started one.",
                socket.display()
            ),
            ReachWhy::StartRefused { state_dir, older_answered: true } => write!(
                f,
                "an older server answered in {} and could not be stopped.",
                state_dir.display()
            ),
            ReachWhy::StartRefused { state_dir, older_answered: false } => write!(
                f,
                "no server answered in {}, and starting one was not allowed.",
                state_dir.display()
            ),
            ReachWhy::StartFailed { error } => write!(f, "starting it failed ({error})."),
            ReachWhy::NoAnswer { log_file, waited } => write!(
                f,
                "it was started but did not answer within {} seconds; its log is {}.",
                waited.as_secs(),
                log_file.display()
            ),
        }
    }
}
