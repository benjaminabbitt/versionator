//! The command tree: every command, flag and argument of `versionator`.

use clap::{Arg, Command};
use cli_support::detailed_exitcode_arg;

/// The name of the global `--format` flag.
pub const FORMAT: &str = "format";

/// The program: `-h`, `--version`, `--format` and `--detailed-exitcode`. Its
/// commands arrive with the phases that build them.
pub fn command(version: &'static str) -> Command {
    Command::new("versionator")
        .version(version)
        .about("Semantic versions from a VERSION file")
        .arg(detailed_exitcode_arg())
        .arg(
            Arg::new(FORMAT)
                .long(FORMAT)
                .value_name("fmt")
                .value_parser(["json", "text"])
                .global(true)
                .help("json or text; json when stdout is not a terminal"),
        )
}
