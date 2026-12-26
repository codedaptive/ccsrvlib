use super::{run_relay, run_server, run_stop, tool_for_name};
use std::process::ExitCode;

pub fn run_cli(version: &'static str) -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (Some(name), Some(action), None) = (args.next(), args.next(), args.next()) else {
        return usage();
    };
    let tool = || tool_for_name(name.leak());
    let outcome = match action.as_str() {
        "serve" => tool().and_then(|tool| run_server(&tool, version)),
        "relay" => tool().and_then(|tool| run_relay(&tool, version)),
        "stop" => tool().and_then(|tool| run_stop(&tool).map(|_| ())),
        _ => return usage(),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("usage: ccsrv-reference-server <tool> <serve|relay|stop>");
    ExitCode::from(2)
}
