use ccsrv_daemon::ToolId;
use ccsrv_reference_server::{run_relay, run_server, run_stop, tool_for_name};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [name, action] = args.as_slice() else {
        return usage();
    };
    let action: fn(&ToolId) -> Result<(), String> = match action.as_str() {
        "serve" => run_server,
        "relay" => run_relay,
        "stop" => |tool| run_stop(tool).map(|_| ()),
        _ => return usage(),
    };
    match tool_for_name(name).and_then(|tool| action(&tool)) {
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
