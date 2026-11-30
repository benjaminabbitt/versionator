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
pub(crate) const TARGET: &str = "target";
pub(crate) const WHEN: &str = "when";
pub(crate) const VALUE: &str = "value";
pub(crate) const KEY: &str = "key";
pub(crate) const NUMBER: &str = "number";
pub(crate) const FILE: &str = "file";
pub(crate) const PATH: &str = "path";
pub(crate) const SHELL: &str = "shell";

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
        .subcommand(support())
        .subcommand(version_command())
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

fn word(name: &'static str, help: &'static str) -> Arg {
    Arg::new(name).value_name(name).required(true).help(help)
}

fn sub(name: &'static str, about: &'static str) -> Command {
    Command::new(name).about(about)
}

fn config() -> Command {
    Command::new("config")
        .about("What the configuration and the repository give a template, and the configuration itself")
        .subcommand_required(true)
        .subcommand(sub("vars", "Every template variable and its value"))
        .subcommand(config_prefix())
        .subcommand(config_custom())
        .subcommand(declared("prerelease", "The pre-release the VERSION file declares"))
        .subcommand(declared("metadata", "The build metadata the VERSION file declares"))
        .subcommand(config_stamp())
        .subcommand(config_dirty())
        .subcommand(config_release())
        .subcommand(config_updates())
}

// reprise:accept-drift: declarative clap command trees: the shape repeats, the words differ
fn config_prefix() -> Command {
    sub(
        "prefix",
        "The prefix of versions in tags and in what is printed",
    )
    .subcommand_required(true)
    .subcommand(sub("set", "Use this prefix (v or V)").arg(word("prefix", "v or V")))
    .subcommand(sub("enable", "Use the prefix v"))
    .subcommand(sub("disable", "Use no prefix"))
    .subcommand(sub("status", "Say whether a prefix is used"))
}

// reprise:accept-drift: declarative clap command trees: the shape repeats, the words differ
fn config_custom() -> Command {
    sub("custom", "Variables of your own, for every template")
        .subcommand_required(true)
        .subcommand(
            sub("set", "Set a variable")
                .arg(word(KEY, "The variable's name"))
                .arg(word(VALUE, "Its value")),
        )
        .subcommand(sub("get", "Print a variable's value").arg(word(KEY, "The variable's name")))
        .subcommand(sub("list", "Print every variable"))
        .subcommand(
            sub("delete", "Remove a variable; one that is not set is fine")
                .arg(word(KEY, "The variable's name")),
        )
}

fn declared(name: &'static str, about: &'static str) -> Command {
    sub(name, about)
        .subcommand_required(true)
        .subcommand(
            sub(
                "set",
                "Write it to the VERSION file and the configured updates",
            )
            .arg(word(VALUE, "Dot-separated identifiers")),
        )
        .subcommand(sub("clear", "Take it out of the VERSION file"))
        .subcommand(sub("status", "Print what the VERSION file declares"))
}

fn config_stamp() -> Command {
    let target = || {
        Arg::new(TARGET)
            .value_name("target")
            .required(true)
            .value_parser(["prerelease", "metadata"])
            .help("Which identifiers the rule adds to")
    };
    sub("stamp", "The rules that add identifiers to a stamp")
        .subcommand_required(true)
        .subcommand(sub("list", "Print every rule, by target and number"))
        .subcommand(
            sub("add", "Add a rule after the others")
                .arg(target())
                .arg(
                    Arg::new(WHEN)
                        .long(WHEN)
                        .value_name("condition")
                        .action(ArgAction::Append)
                        .help("on-tag, off-tag, dirty, clean, branch:<glob> or not-branch:<glob>; repeat for more"),
                )
                .arg(
                    Arg::new(VALUE)
                        .long(VALUE)
                        .required(true)
                        .value_name("identifiers")
                        .help("Dot-separated, with {hash}, {short_hash}, {medium_hash}, {datetime}, {commits_since}, {branch}, {latest_tag}"),
                ),
        )
        .subcommand(
            sub("remove", "Remove a rule by its number")
                .arg(target())
                .arg(Arg::new(NUMBER).required(true).value_parser(clap::value_parser!(usize))),
        )
        .subcommand(sub("reset", "Go back to the default rules of a target").arg(target()))
}

fn config_dirty() -> Command {
    sub("dirty", "What makes the tree dirty")
        .subcommand_required(true)
        .subcommand(
            sub(
                "set",
                "all counts untracked files, tracked only modified ones",
            )
            .arg(word("counts", "all or tracked")),
        )
        .subcommand(sub("status", "Print what counts"))
}

fn config_release() -> Command {
    sub("release", "What a release makes and what it calls it")
        .subcommand_required(true)
        .subcommand(
            sub("branch", "Make a release branch (create) or not (none)")
                .arg(word("branch", "create or none")),
        )
        .subcommand(
            sub(
                "set",
                "Set tag-template, branch-template, message-template or branch-prefix",
            )
            .arg(word(KEY, "Which"))
            .arg(word(VALUE, "Its value")),
        )
        .subcommand(sub("status", "Print the release settings"))
}

fn config_updates() -> Command {
    sub(
        "updates",
        "Fields of other files the version is written into",
    )
    .subcommand_required(true)
    .subcommand(sub("list", "Print every update, by number"))
    .subcommand(
        sub("add", "Add an update")
            .arg(Arg::new(FILE).long(FILE).required(true).value_name("file"))
            .arg(
                Arg::new(PATH)
                    .long(PATH)
                    .required(true)
                    .value_name("path")
                    .help("A dotted path into the document"),
            )
            .arg(
                Arg::new(TEMPLATE)
                    .long(TEMPLATE)
                    .required(true)
                    .value_name("template"),
            )
            .arg(
                Arg::new("file-format")
                    .long("file-format")
                    .value_name("format")
                    .value_parser(["json", "yaml", "toml"])
                    .help("When the file's name does not say it"),
            ),
    )
    .subcommand(
        sub("remove", "Remove an update by its number").arg(
            Arg::new(NUMBER)
                .required(true)
                .value_parser(clap::value_parser!(usize)),
        ),
    )
}

fn support() -> Command {
    sub("support", "Shell completion and the machine-readable description of this program")
        .subcommand_required(true)
        .subcommand(
            sub("completion", "A completion script for a shell").arg(
                Arg::new(SHELL)
                    .value_name("shell")
                    .required(true)
                    .value_parser(["bash", "zsh", "fish", "powershell"]),
            ),
        )
        .subcommand(
            sub("schema", "The commands, flags and template variables as JSON; with --config, the JSON Schema of the configuration")
                .arg(output_file("Write it to this file"))
                .arg(
                    Arg::new(CONFIG)
                        .long(CONFIG)
                        .action(ArgAction::SetTrue)
                        .help("The configuration's JSON Schema instead"),
                ),
        )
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

// reprise:accept-drift: declarative clap command trees: the shape repeats, the words differ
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

// reprise:accept-drift: declarative clap command trees: the shape repeats, the words differ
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

fn version_command() -> Command {
    sub("version", "This program's own version")
}
