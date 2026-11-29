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
pub(crate) const VERSION_ARG: &str = "version";
pub(crate) const LEVEL: &str = "level";
pub(crate) const DIRECTION: &str = "direction";
pub(crate) const DRY_RUN: &str = "dry-run";
pub(crate) const MODE: &str = "mode";
pub(crate) const MESSAGE: &str = "message";
pub(crate) const NO_BRANCH: &str = "no-branch";
pub(crate) const FORCE: &str = "force";
pub(crate) const REMOTE: &str = "remote";
pub(crate) const CONFIG: &str = "config";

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
        .subcommand(set_command())
        .subcommand(bump())
        .subcommand(release())
        .subcommand(init())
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

fn set_command() -> Command {
    Command::new("set")
        .about("Write a version to the VERSION file and the configured updates")
        .arg(
            Arg::new(VERSION_ARG)
                .value_name("version")
                .required(true)
                .help("Any SemVer version, with or without a leading v"),
        )
}

fn bump() -> Command {
    Command::new("bump")
        .about("Raise or lower the version; with no level, as the commits since the latest tag say")
        .arg(
            Arg::new(LEVEL)
                .value_name("level")
                .value_parser(["major", "minor", "patch"])
                .requires(DIRECTION)
                .help("The part of the version to change"),
        )
        .arg(
            Arg::new(DIRECTION)
                .value_name("direction")
                .value_parser(["increment", "decrement"])
                .requires(LEVEL)
                .help("Which way"),
        )
        .arg(
            Arg::new(DRY_RUN)
                .long(DRY_RUN)
                .action(ArgAction::SetTrue)
                .help("Say what would change and change nothing"),
        )
        .arg(
            Arg::new(MODE)
                .long(MODE)
                .value_name("mode")
                .value_parser(["semver", "conventional", "all"])
                .default_value("all")
                .help("Which commits count: +semver: markers, Conventional Commits, or both"),
        )
}

fn release() -> Command {
    Command::new("release")
        .about("Commit VERSION and the updates, tag the version and make the release branch")
        .arg(
            Arg::new(MESSAGE)
                .long(MESSAGE)
                .short('m')
                .value_name("message")
                .global(true)
                .help("The tag's message"),
        )
        .arg(
            Arg::new(NO_BRANCH)
                .long(NO_BRANCH)
                .action(ArgAction::SetTrue)
                .global(true)
                .help("Make no release branch"),
        )
        .arg(
            Arg::new(FORCE)
                .long(FORCE)
                .action(ArgAction::SetTrue)
                .global(true)
                .help("Move a tag or a branch that is on another commit"),
        )
        .subcommand(
            Command::new("push")
                .about("Release, then push the tag and the branch in one atomic push")
                .arg(
                    Arg::new(REMOTE)
                        .long(REMOTE)
                        .value_name("remote")
                        .default_value("origin")
                        .help("Where to push"),
                ),
        )
}

fn init() -> Command {
    Command::new("init")
        .about("Start a project: a VERSION file, and with --config a configuration")
        .after_help(
            "To stamp builds from a git hook, run versionator in lefthook.yml:\n\n  \
             pre-push:\n    commands:\n      version:\n        run: versionator --format text output version",
        )
        .arg(
            Arg::new(FORCE)
                .long(FORCE)
                .action(ArgAction::SetTrue)
                .help("Replace files that are there"),
        )
        .arg(
            Arg::new(VERSION_ARG)
                .long(VERSION_ARG)
                .value_name("version")
                .help("The first version (0.0.1 when omitted)"),
        )
        .arg(
            Arg::new(CONFIG)
                .long(CONFIG)
                .action(ArgAction::SetTrue)
                .help("Also write .versionator.yaml"),
        )
}
