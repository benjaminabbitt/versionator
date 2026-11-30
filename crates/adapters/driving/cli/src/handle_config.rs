//! `config`: which of its commands was asked, and what it said.

use std::io::Write;

use clap::ArgMatches;
use cli_support::Failure;
use serde::Serialize;
use versionator_app::{
    ConfigCommand, CustomCommand, DeclaredCommand, DeclaredPart, DirtyCommand, PrefixCommand,
    ReleaseCommand, StampCommand, UpdatesCommand,
};

use crate::command::{FILE, KEY, NUMBER, PATH, TARGET, TEMPLATE, VALUE, WHEN};
use crate::handle::{app_failure, options, Run};

type Outcome = Result<(), Failure>;

/// What a `config` command said and wrote.
#[derive(Serialize)]
pub struct ConfigAnswer {
    pub lines: Vec<String>,
    pub wrote: Vec<String>,
}

fn word(matches: &ArgMatches, name: &str) -> String {
    matches.get_one::<String>(name).cloned().unwrap_or_default()
}

fn number(matches: &ArgMatches) -> usize {
    matches
        .get_one::<usize>(NUMBER)
        .copied()
        .unwrap_or_default()
}

/// The command a `config` line names, from its matches; none for `vars`.
pub(crate) fn command_of(group: &str, leaf: &str, matches: &ArgMatches) -> Option<ConfigCommand> {
    let w = |name: &str| word(matches, name);
    Some(match (group, leaf) {
        ("prefix", "set") => ConfigCommand::Prefix(PrefixCommand::Set(w("prefix"))),
        ("prefix", "enable") => ConfigCommand::Prefix(PrefixCommand::Enable),
        ("prefix", "disable") => ConfigCommand::Prefix(PrefixCommand::Disable),
        ("prefix", "status") => ConfigCommand::Prefix(PrefixCommand::Status),
        ("custom", "set") => ConfigCommand::Custom(CustomCommand::Set {
            key: w(KEY),
            value: w(VALUE),
        }),
        ("custom", "get") => ConfigCommand::Custom(CustomCommand::Get { key: w(KEY) }),
        ("custom", "list") => ConfigCommand::Custom(CustomCommand::List),
        ("custom", "delete") => ConfigCommand::Custom(CustomCommand::Delete { key: w(KEY) }),
        ("prerelease" | "metadata", _) => {
            let part = if group == "prerelease" {
                DeclaredPart::Prerelease
            } else {
                DeclaredPart::Metadata
            };
            let command = match leaf {
                "set" => DeclaredCommand::Set(w(VALUE)),
                "clear" => DeclaredCommand::Clear,
                _ => DeclaredCommand::Status,
            };
            ConfigCommand::Declared(part, command)
        }
        ("stamp", "list") => ConfigCommand::Stamp(StampCommand::List),
        ("stamp", "add") => ConfigCommand::Stamp(StampCommand::Add {
            target: w(TARGET),
            when: matches
                .get_many::<String>(WHEN)
                .into_iter()
                .flatten()
                .cloned()
                .collect(),
            value: w(VALUE),
        }),
        ("stamp", "remove") => ConfigCommand::Stamp(StampCommand::Remove {
            target: w(TARGET),
            number: number(matches),
        }),
        ("stamp", "reset") => ConfigCommand::Stamp(StampCommand::Reset { target: w(TARGET) }),
        ("dirty", "set") => ConfigCommand::Dirty(DirtyCommand::Set(w("counts"))),
        ("dirty", "status") => ConfigCommand::Dirty(DirtyCommand::Status),
        ("release", "branch") => ConfigCommand::Release(ReleaseCommand::Branch(w("branch"))),
        ("release", "set") => ConfigCommand::Release(ReleaseCommand::Set {
            key: w(KEY),
            value: w(VALUE),
        }),
        ("release", "status") => ConfigCommand::Release(ReleaseCommand::Status),
        ("updates", "list") => ConfigCommand::Updates(UpdatesCommand::List),
        ("updates", "add") => ConfigCommand::Updates(UpdatesCommand::Add {
            file: w(FILE),
            path: w(PATH),
            template: w(TEMPLATE),
            format: matches.get_one::<String>("file-format").cloned(),
        }),
        ("updates", "remove") => ConfigCommand::Updates(UpdatesCommand::Remove {
            number: number(matches),
        }),
        _ => return None,
    })
}

impl Run<'_, '_> {
    pub fn config(
        &self,
        command: &ConfigCommand,
        out: &mut dyn Write,
        err: &mut dyn Write,
    ) -> Outcome {
        let done = self
            .app
            .config(options(self.matches), command)
            .map_err(app_failure)?;
        self.notices(&done.warnings, err);
        let answer = ConfigAnswer {
            lines: done.lines.clone(),
            wrote: done.wrote.iter().map(|path| self.app.shown(path)).collect(),
        };
        self.answer(out, &answer, |out| {
            done.lines
                .iter()
                .try_for_each(|line| writeln!(out, "{line}"))
        })
    }
}
