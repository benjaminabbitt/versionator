//! versionator's command line: the parser, the rendering and the exit of every
//! call.

mod command;
mod error;

use std::ffi::OsString;
use std::io::Write;

use clap::Command;
use cli_support::{exit_statuses, say_failure, usage_exit, Exit, ExitClass, ExitStatuses};
use presentation::{Catalog, Format};

pub use command::{command, FORMAT};
pub use error::{CliError, EN_US};

/// The name failures are said under.
const PROGRAM: &str = "versionator";

/// How a call ended: its exit, and the statuses the line asked for, which the
/// composition root turns it into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ended {
    pub statuses: ExitStatuses,
    pub exit: Exit,
}

/// Run one command line, `args` with the program name first, answering on
/// `out` and saying failures on `err`. Without `--format` the answer is json
/// off a terminal and text on one.
pub fn run(
    version: &'static str,
    args: Vec<OsString>,
    stdout_is_terminal: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Ended {
    match command(version).try_get_matches_from(&args) {
        Ok(matches) => Ended {
            statuses: exit_statuses(&matches),
            exit: say_help(command(version), out),
        },
        Err(error) => {
            let format = Format::choose(false, asked_format(&args), stdout_is_terminal);
            Ended {
                statuses: ExitStatuses::new(asks_detailed(&args)),
                exit: say_parse_error(&error, format, out, err),
            }
        }
    }
}

/// The words before any `--`: after it they are operands, never flags.
fn flag_words(args: &[OsString]) -> impl Iterator<Item = &OsString> {
    args.iter().skip(1).take_while(|word| *word != "--")
}

/// Whether the line asked for `--detailed-exitcode`, read from the words
/// themselves: a line the parser refused has no matches to read it from.
fn asks_detailed(args: &[OsString]) -> bool {
    let flag = format!("--{}", cli_support::DETAILED_EXITCODE);
    flag_words(args).any(|word| *word == *flag)
}

/// The `--format` the line gave, read from the words themselves, in either
/// spelling (`--format json`, `--format=json`); the last one wins, as the
/// parser's does. An unknown value is the parser's to refuse.
fn asked_format(args: &[OsString]) -> Option<Format> {
    let words: Vec<&str> = flag_words(args).filter_map(|word| word.to_str()).collect();
    let flag = format!("--{FORMAT}");
    let prefix = format!("{flag}=");
    let mut asked = None;
    for (at, word) in words.iter().enumerate() {
        let value = match word.strip_prefix(&prefix) {
            Some(value) => Some(value),
            None if *word == flag => words.get(at + 1).copied(),
            None => None,
        };
        if let Some(format) = value.and_then(|value| value.parse().ok()) {
            asked = Some(format);
        }
    }
    asked
}

/// Help and the version are answers, on `out`; a usage error is a refusal,
/// a coded diagnostic on `err`.
fn say_parse_error(
    error: &clap::Error,
    format: Format,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    if !error.use_stderr() {
        return match write!(out, "{}", error.render()) {
            Ok(()) => usage_exit(error),
            Err(_) => Exit::FAILED,
        };
    }
    let usage = CliError::Usage {
        message: error.render().to_string().trim_end().to_string(),
    };
    fail(format, &usage, err)
}

/// A bare `versionator`: the help `--help` gives, as an answer.
fn say_help(mut command: Command, out: &mut dyn Write) -> Exit {
    match write!(out, "{}", command.render_help()) {
        Ok(()) => Exit::OK,
        Err(_) => Exit::FAILED,
    }
}

fn fail(format: Format, error: &CliError, err: &mut dyn Write) -> Exit {
    let catalog = Catalog::en_us(&[EN_US]).expect("the crate's own catalog parses");
    match say_failure(PROGRAM, format, &catalog, error, &[], err) {
        Ok(()) => error.exit(),
        Err(_) => Exit::FAILED,
    }
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
