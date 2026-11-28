//! `versionator-rs`: the composition root. It reads the process's arguments
//! and terminal once, runs the command line, and turns its exit into the
//! status the line asked for (`--detailed-exitcode`, bound once by the
//! command line).

use std::io::{self, IsTerminal};
use std::process::ExitCode;

fn main() -> ExitCode {
    let ended = versionator_cli::run(
        env!("CARGO_PKG_VERSION"),
        std::env::args_os().collect(),
        io::stdout().is_terminal(),
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
    );
    ended.statuses.process(ended.exit)
}
