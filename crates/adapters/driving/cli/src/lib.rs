//! versionator's command line: the parser, the rendering and the exit of every
//! call.

mod command;
mod error;
mod handle;
mod handle_config;
mod handle_write;
mod render;
mod schema;
mod support;

use std::ffi::OsString;
use std::io::Write;

use clap::{ArgMatches, Command};
use cli_support::{exit_statuses, say_failure, usage_exit, Exit, ExitClass, ExitStatuses};
use presentation::{Catalog, Format, Source};
use versionator_app::App;

use crate::handle::Run;

pub use command::{command, FORMAT};
pub use error::{CliError, EN_US};

/// The name failures are said under.
pub(crate) const PROGRAM: &str = "versionator";

/// How a call ended: its exit, and the statuses the line asked for, which the
/// composition root turns it into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ended {
    pub statuses: ExitStatuses,
    pub exit: Exit,
}

/// What a call is made with: the program's arguments and terminal, the
/// application it drives, and the catalogs its diagnostics are said from.
pub struct Context<'a> {
    pub version: &'static str,
    /// The program's name first, then its arguments.
    pub args: Vec<OsString>,
    pub stdout_is_terminal: bool,
    pub app: &'a App<'a>,
    /// Every crate's catalog: this one's, the application's, the adapters'.
    pub catalogs: &'a [Source],
    /// The JSON Schema of the configuration, for `support schema --config`.
    pub config_schema: &'static str,
}

/// Run one command line, answering on `out` and saying failures on `err`.
/// Without `--format` the answer is json off a terminal and text on one.
pub fn run(context: &Context<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Ended {
    let args = &context.args;
    let catalog = Catalog::en_us(context.catalogs).expect("the crates' catalogs parse");
    match command(context.version).try_get_matches_from(args) {
        Ok(matches) => {
            let format = Format::choose(false, asked_format(args), context.stdout_is_terminal);
            Ended {
                statuses: exit_statuses(&matches),
                exit: dispatch(context, &matches, format, &catalog, out, err),
            }
        }
        Err(error) => {
            let format = Format::choose(false, asked_format(args), context.stdout_is_terminal);
            Ended {
                statuses: ExitStatuses::new(asks_detailed(args)),
                exit: say_parse_error(&error, format, &catalog, out, err),
            }
        }
    }
}

fn dispatch(
    context: &Context<'_>,
    matches: &ArgMatches,
    format: Format,
    catalog: &Catalog,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    fn with<'a, 'app>(
        context: &'a Context<'app>,
        leaf: &'a ArgMatches,
        format: Format,
        catalog: &'a Catalog,
    ) -> Run<'a, 'app> {
        Run {
            app: context.app,
            matches: leaf,
            format,
            catalog,
        }
    }
    let run_with = |leaf| with(context, leaf, format, catalog);
    let outcome = match matches.subcommand() {
        Some(("output", output)) => match output.subcommand() {
            Some(("version", leaf)) => run_with(leaf).version(out, err),
            Some(("ci", leaf)) => run_with(leaf).ci(out, err),
            Some(("emit", leaf)) => match leaf.subcommand() {
                Some(("dump", dump)) => run_with(dump).dump(out),
                _ => run_with(leaf).emit(out, err),
            },
            _ => return say_help(command(context.version), out),
        },
        Some(("set", leaf)) => run_with(leaf).set(out, err),
        Some(("bump", leaf)) => run_with(leaf).bump(out, err),
        Some(("release", leaf)) => run_with(leaf).release(out, err),
        Some(("init", leaf)) => run_with(leaf).init(out),
        Some(("version", leaf)) => run_with(leaf).program_version(context.version, out),
        Some(("config", config)) => match config.subcommand() {
            Some(("vars", leaf)) => run_with(leaf).vars(out, err),
            Some((group, group_matches)) => match group_matches.subcommand() {
                Some((leaf_name, leaf)) => {
                    match handle_config::command_of(group, leaf_name, leaf) {
                        Some(config_command) => run_with(leaf).config(&config_command, out, err),
                        None => return say_help(command(context.version), out),
                    }
                }
                None => return say_help(command(context.version), out),
            },
            _ => return say_help(command(context.version), out),
        },
        Some(("support", support)) => match support.subcommand() {
            Some(("completion", leaf)) => run_with(leaf).completion(context.version, out),
            Some(("schema", leaf)) => {
                run_with(leaf).schema(context.version, context.config_schema, out)
            }
            _ => return say_help(command(context.version), out),
        },
        _ => return say_help(command(context.version), out),
    };
    match outcome {
        Ok(()) => Exit::OK,
        Err(failure) => {
            let said = say_failure(
                PROGRAM,
                format,
                catalog,
                &*failure.cause,
                &failure.refusals,
                err,
            );
            match said {
                Ok(()) => failure.exit,
                Err(_) => Exit::FAILED,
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
    // reprise:accept-drift: the same loop shape over unrelated data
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
    catalog: &Catalog,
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
    fail(format, catalog, &usage, err)
}

/// A bare `versionator`: the help `--help` gives, as an answer.
fn say_help(mut command: Command, out: &mut dyn Write) -> Exit {
    match write!(out, "{}", command.render_help()) {
        Ok(()) => Exit::OK,
        Err(_) => Exit::FAILED,
    }
}

fn fail(format: Format, catalog: &Catalog, error: &CliError, err: &mut dyn Write) -> Exit {
    match say_failure(PROGRAM, format, catalog, error, &[], err) {
        Ok(()) => error.exit(),
        Err(_) => Exit::FAILED,
    }
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;

#[cfg(test)]
#[path = "commands.test.rs"]
mod commands_tests;

#[cfg(test)]
#[path = "config_commands.test.rs"]
mod config_commands_tests;
