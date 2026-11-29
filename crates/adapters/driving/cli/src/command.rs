//! The command tree: every command, flag and argument of `versionator`.

use clap::{Arg, ArgAction, Command};
use cli_support::detailed_exitcode_arg;
use versionator_emit::{Format, Provider};

/// The name of the global `--format` flag.
pub const FORMAT: &str = "format";
pub(crate) const IGNORE_UNTRACKED: &str = "ignore-untracked";
pub(crate) const TEMPLATE: &str = "template";
pub(crate) const TEMPLATE_FILE: &str = "template-file";
pub(crate) const SET: &str = "set";
pub(crate) const OUTPUT: &str = "output";
pub(crate) const PROVIDER: &str = "provider";
pub(crate) const PREFIX: &str = "prefix";
pub(crate) const EMIT_FORMAT: &str = "emit-format";

/// The program: its global flags and the read-only commands.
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
        .arg(
            Arg::new(IGNORE_UNTRACKED)
                .long(IGNORE_UNTRACKED)
                .action(ArgAction::SetTrue)
                .global(true)
                .help("Untracked files do not make the tree dirty"),
        )
        .subcommand(output())
        .subcommand(config())
}

fn set() -> Arg {
    Arg::new(SET)
        .long(SET)
        .value_name("KEY=VALUE")
        .action(ArgAction::Append)
        .help("Set a template variable; repeat for more")
}

fn output_file(help: &'static str) -> Arg {
    Arg::new(OUTPUT)
        .long(OUTPUT)
        .short('o')
        .value_name("file")
        .help(help)
}

fn emit_format() -> Arg {
    Arg::new(EMIT_FORMAT)
        .value_name("format")
        .help(format!("One of: {}", Format::names()))
}

fn output() -> Command {
    Command::new("output")
        .about("Print the version, for people and for build systems")
        .subcommand_required(true)
        .subcommand(
            Command::new("version")
                .about("The stamped version, or a template of it")
                .arg(
                    Arg::new(TEMPLATE)
                        .long(TEMPLATE)
                        .short('t')
                        .value_name("template")
                        .help("A Mustache template to render instead of the stamp"),
                )
                .arg(set()),
        )
        .subcommand(
            Command::new("ci")
                .about("The version as a CI provider's variables")
                .after_help(
                    "In a script, ask for the plain text: versionator --format text output ci",
                )
                .arg(
                    Arg::new(PROVIDER)
                        .long(PROVIDER)
                        .value_name("provider")
                        .help(format!(
                            "One of: {}; detected from the environment when omitted",
                            provider_names()
                        )),
                )
                .arg(
                    Arg::new(PREFIX)
                        .long(PREFIX)
                        .value_name("prefix")
                        .help("Put before every variable's name (MYAPP_ gives MYAPP_VERSION)"),
                )
                .arg(output_file("Write the variables to this file")),
        )
        .subcommand(emit())
}

fn provider_names() -> String {
    Provider::all()
        .iter()
        .map(|provider| provider.name())
        .collect::<Vec<_>>()
        .join(", ")
}

fn emit() -> Command {
    Command::new("emit")
        .about("The version in a language's or tool's format")
        .after_help(
            "In a script, ask for the plain text: versionator --format text output emit python",
        )
        .args_conflicts_with_subcommands(true)
        .arg(emit_format())
        .arg(
            Arg::new(TEMPLATE)
                .long(TEMPLATE)
                .short('t')
                .value_name("template")
                .help("A Mustache template to render instead of a format's"),
        )
        .arg(
            Arg::new(TEMPLATE_FILE)
                .long(TEMPLATE_FILE)
                .short('f')
                .value_name("file")
                .help("A file holding the Mustache template"),
        )
        .arg(set())
        .arg(output_file("Write the text to this file"))
        .subcommand(
            Command::new("dump")
                .about("A format's template, to start a template of your own from")
                .arg(emit_format().required(true))
                .arg(output_file("Write the template to this file")),
        )
}

fn config() -> Command {
    Command::new("config")
        .about("What the configuration and the repository give a template")
        .subcommand_required(true)
        .subcommand(Command::new("vars").about("Every template variable and its value"))
}
