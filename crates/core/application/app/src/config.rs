//! `config`: the configuration file and the declared parts of VERSION,
//! changed and shown.
//!
//! Every change to the file is made where it stands, by key path, so the rest
//! of the file keeps its comments; a Go-era file is written back as the
//! current generation.

use std::path::PathBuf;

use coded_diagnostic::Report;
use versionator_ports::{ConfigEdit, ConfigValue, Settings};
use versionator_stamp::{Condition, Rule, Target};

use crate::{App, Error, Options};

#[derive(Clone, Debug)]
pub enum ConfigCommand {
    Prefix(PrefixCommand),
    Custom(CustomCommand),
    Declared(DeclaredPart, DeclaredCommand),
    Stamp(StampCommand),
    Dirty(DirtyCommand),
    Release(ReleaseCommand),
    Updates(UpdatesCommand),
}

#[derive(Clone, Debug)]
pub enum PrefixCommand {
    /// `v` or `V`.
    Set(String),
    Enable,
    Disable,
    Status,
}

#[derive(Clone, Debug)]
pub enum CustomCommand {
    Set { key: String, value: String },
    Get { key: String },
    List,
    Delete { key: String },
}

/// The part of VERSION the command is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeclaredPart {
    Prerelease,
    Metadata,
}

#[derive(Clone, Debug)]
pub enum DeclaredCommand {
    Set(String),
    Clear,
    Status,
}

#[derive(Clone, Debug)]
pub enum StampCommand {
    List,
    Add {
        /// `prerelease` or `metadata`.
        target: String,
        when: Vec<String>,
        value: String,
    },
    /// The rule `number` of the target's list, counted from 1.
    Remove {
        target: String,
        number: usize,
    },
    /// The target's rules are the default ones again.
    Reset {
        target: String,
    },
}

#[derive(Clone, Debug)]
pub enum DirtyCommand {
    /// `all` or `tracked`.
    Set(String),
    Status,
}

#[derive(Clone, Debug)]
pub enum ReleaseCommand {
    /// `create` or `none`.
    Branch(String),
    /// A template or the branch prefix, by its key.
    Set {
        key: String,
        value: String,
    },
    Status,
}

#[derive(Clone, Debug)]
pub enum UpdatesCommand {
    List,
    Add {
        file: String,
        path: String,
        template: String,
        format: Option<String>,
    },
    /// The update `number`, counted from 1.
    Remove {
        number: usize,
    },
}

/// What a `config` command did: the lines to say, and the files it wrote.
#[derive(Debug, Default)]
pub struct ConfigDone {
    pub lines: Vec<String>,
    pub wrote: Vec<PathBuf>,
    pub warnings: Vec<Report>,
}

const PREFIXES: &str = "v, V";
const TARGETS: &str = "prerelease, metadata";
const RELEASE_KEYS: [(&str, &str); 4] = [
    ("tag-template", "tagTemplate"),
    ("branch-template", "branchTemplate"),
    ("message-template", "messageTemplate"),
    ("branch-prefix", "branchPrefix"),
];

fn text(value: &str) -> ConfigValue {
    ConfigValue::Text(value.to_string())
}

fn invalid(name: &'static str, value: &str, allowed: &str) -> Error {
    Error::InvalidArgument {
        name,
        value: value.to_string(),
        allowed: allowed.to_string(),
    }
}

fn target_of(word: &str) -> Result<Target, Error> {
    match word {
        "prerelease" => Ok(Target::Prerelease),
        "metadata" => Ok(Target::Metadata),
        other => Err(invalid("rule target", other, TARGETS)),
    }
}

fn rule_value(rule: &Rule) -> ConfigValue {
    ConfigValue::Map(vec![
        (
            "when".to_string(),
            ConfigValue::List(rule.when().iter().map(|c| text(&c.to_string())).collect()),
        ),
        ("value".to_string(), text(rule.value())),
    ])
}

fn rules_of(settings: &Settings, target: Target) -> Vec<&Rule> {
    settings
        .template
        .rules()
        .iter()
        .filter(|rule| rule.target() == target)
        .collect()
}

fn describe(rule: &Rule) -> String {
    let when: Vec<String> = rule.when().iter().map(ToString::to_string).collect();
    format!(
        "{} -> {}",
        if when.is_empty() {
            "always".to_string()
        } else {
            when.join(" and ")
        },
        rule.value()
    )
}

impl App<'_> {
    /// Where the configuration is: beside the VERSION file when there is
    /// one, in the working directory otherwise.
    fn config_dir(&self) -> Result<PathBuf, Error> {
        let services = &self.services;
        let root = services.repository.root(&self.cwd)?;
        let found = services.version_files.find(&self.cwd, root.as_deref())?;
        Ok(found
            .and_then(|path| path.parent().map(PathBuf::from))
            .unwrap_or_else(|| self.cwd.clone()))
    }

    pub fn config(&self, options: Options, command: &ConfigCommand) -> Result<ConfigDone, Error> {
        match command {
            ConfigCommand::Declared(part, command) => self.declared(options, *part, command),
            _ => self.in_file(options, command),
        }
    }

    fn edits(
        &self,
        dir: &std::path::Path,
        edits: &[ConfigEdit],
        done: &mut ConfigDone,
    ) -> Result<(), Error> {
        let written = self.services.config_edits.edit(dir, edits)?;
        if written.migrated {
            done.lines.push(format!(
                "Migrated {} to schema version 1",
                self.shown(&written.path)
            ));
        }
        done.wrote.push(written.path);
        Ok(())
    }

    fn in_file(&self, options: Options, command: &ConfigCommand) -> Result<ConfigDone, Error> {
        let dir = self.config_dir()?;
        let loaded = self.services.config.load(&dir)?;
        let mut done = ConfigDone {
            warnings: loaded.warnings.clone(),
            ..ConfigDone::default()
        };
        let settings = &loaded.settings;
        let _ = options;
        let (edits, said) = match command {
            ConfigCommand::Prefix(command) => prefix(settings, command)?,
            ConfigCommand::Custom(command) => custom(settings, command)?,
            ConfigCommand::Stamp(command) => stamp(settings, command)?,
            ConfigCommand::Dirty(command) => dirty(settings, command)?,
            ConfigCommand::Release(command) => release(settings, command)?,
            ConfigCommand::Updates(command) => updates(settings, command)?,
            ConfigCommand::Declared(..) => unreachable!("declared parts are VERSION's"),
        };
        if !edits.is_empty() {
            self.edits(&dir, &edits, &mut done)?;
        }
        done.lines.extend(said);
        Ok(done)
    }

    fn declared(
        &self,
        options: Options,
        part: DeclaredPart,
        command: &DeclaredCommand,
    ) -> Result<ConfigDone, Error> {
        let resolved = self.resolve(options)?;
        let declared = &resolved.declared;
        let (shown, current) = match part {
            DeclaredPart::Prerelease => ("Pre-release", declared.prerelease_string()),
            DeclaredPart::Metadata => ("Metadata", declared.metadata_string()),
        };
        let mut done = ConfigDone {
            warnings: resolved.warnings.clone(),
            ..ConfigDone::default()
        };
        let to = match command {
            DeclaredCommand::Status => {
                let value = if current.is_empty() {
                    "(none)"
                } else {
                    current.as_str()
                };
                done.lines.push(format!("{shown}: {value}"));
                return Ok(done);
            }
            DeclaredCommand::Clear => match part {
                DeclaredPart::Prerelease => declared.without_prerelease(),
                DeclaredPart::Metadata => declared.without_metadata(),
            },
            DeclaredCommand::Set(value) => match part {
                DeclaredPart::Prerelease => declared.with_prerelease(value),
                DeclaredPart::Metadata => declared.with_metadata(value),
            }
            .map_err(|cause| Error::InvalidVersion {
                text: value.clone(),
                cause,
            })?,
        };
        let moved = self.write_version(resolved, to, false)?;
        done.warnings.extend(moved.warnings);
        done.lines.push(format!("{shown} is now {}", moved.to));
        done.wrote = moved.written;
        Ok(done)
    }
}

type Change = (Vec<ConfigEdit>, Vec<String>);

/// `value` written at `path` when it is one of `allowed`; a refusal naming
/// `name` otherwise.
fn choose(
    path: &[&str],
    value: &str,
    name: &'static str,
    allowed: &[&str],
) -> Result<Change, Error> {
    if !allowed.contains(&value) {
        return Err(invalid(name, value, &allowed.join(", ")));
    }
    Ok((
        vec![ConfigEdit::set(path, value)],
        vec![format!("{} is now {value}", path.join("."))],
    ))
}

/// `items` but the one at `gone`.
fn without<T>(items: impl IntoIterator<Item = T>, gone: usize) -> Vec<T> {
    items
        .into_iter()
        .enumerate()
        .filter(|(index, _)| *index != gone)
        .map(|(_, item)| item)
        .collect()
}

/// `number`, counted from 1, as an index into `count` items.
fn index_of(name: &'static str, number: usize, count: usize) -> Result<usize, Error> {
    if number == 0 || number > count {
        return Err(invalid(name, &number.to_string(), &format!("1 to {count}")));
    }
    Ok(number - 1)
}

fn prefix(settings: &Settings, command: &PrefixCommand) -> Result<Change, Error> {
    let write = |value: &str| {
        (
            vec![ConfigEdit::set(&["prefix"], value)],
            vec![format!(
                "Prefix is now {}",
                if value.is_empty() { "disabled" } else { value }
            )],
        )
    };
    Ok(match command {
        PrefixCommand::Set(value) if value == "v" || value == "V" => write(value),
        PrefixCommand::Set(value) => return Err(invalid("prefix", value, PREFIXES)),
        PrefixCommand::Enable => write("v"),
        PrefixCommand::Disable => write(""),
        PrefixCommand::Status => {
            let line = match settings.prefix.as_deref() {
                Some(prefix) if !prefix.is_empty() => format!("Prefix: ENABLED ({prefix})"),
                _ => "Prefix: DISABLED".to_string(),
            };
            (vec![], vec![line])
        }
    })
}

fn custom(settings: &Settings, command: &CustomCommand) -> Result<Change, Error> {
    Ok(match command {
        CustomCommand::Set { key, value } => (
            vec![ConfigEdit::set(&["custom", key], value)],
            vec![format!("Set {key}={value}")],
        ),
        CustomCommand::Get { key } => {
            let value = settings
                .custom
                .iter()
                .rev()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.clone())
                .ok_or_else(|| Error::CustomNotFound { key: key.clone() })?;
            (vec![], vec![value])
        }
        CustomCommand::List => (
            vec![],
            settings
                .custom
                .iter()
                .map(|(key, value)| format!("{key}={value}"))
                .collect(),
        ),
        CustomCommand::Delete { key } => (
            vec![ConfigEdit::Remove {
                path: vec!["custom".to_string(), key.clone()],
            }],
            vec![format!("Deleted {key}")],
        ),
    })
}

fn write_rules(target: &str, rules: &[ConfigValue]) -> ConfigEdit {
    ConfigEdit::Set {
        path: vec!["stamp".to_string(), target.to_string()],
        value: ConfigValue::List(rules.to_vec()),
    }
}

fn stamp(settings: &Settings, command: &StampCommand) -> Result<Change, Error> {
    Ok(match command {
        StampCommand::List => {
            let mut lines = Vec::new();
            for (name, target) in [
                ("prerelease", Target::Prerelease),
                ("metadata", Target::Metadata),
            ] {
                for (index, rule) in rules_of(settings, target).iter().enumerate() {
                    lines.push(format!("{name} {}: {}", index + 1, describe(rule)));
                }
            }
            (vec![], lines)
        }
        StampCommand::Add {
            target,
            when,
            value,
        } => {
            let kind = target_of(target)?;
            let conditions = when
                .iter()
                .map(|word| {
                    word.parse::<Condition>().map_err(|_| {
                        invalid(
                            "condition",
                            word,
                            "on-tag, off-tag, dirty, clean, branch:<glob>, not-branch:<glob>",
                        )
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            let added = Rule::new(conditions, kind, value.clone());
            let mut rules: Vec<ConfigValue> = rules_of(settings, kind)
                .into_iter()
                .map(rule_value)
                .collect();
            rules.push(rule_value(&added));
            (
                vec![write_rules(target, &rules)],
                vec![format!("Added {target} rule: {}", describe(&added))],
            )
        }
        StampCommand::Remove { target, number } => {
            let kind = target_of(target)?;
            let current = rules_of(settings, kind);
            let gone = index_of("rule number", *number, current.len())?;
            let kept = without(current.iter().map(|rule| rule_value(rule)), gone);
            (
                vec![write_rules(target, &kept)],
                vec![format!("Removed {target} rule {number}")],
            )
        }
        StampCommand::Reset { target } => {
            target_of(target)?;
            (
                vec![ConfigEdit::Remove {
                    path: vec!["stamp".to_string(), target.clone()],
                }],
                vec![format!("The {target} rules are the defaults")],
            )
        }
    })
}

// reprise:accept-drift: each setting's command handler: a match over its own commands
fn dirty(settings: &Settings, command: &DirtyCommand) -> Result<Change, Error> {
    Ok(match command {
        DirtyCommand::Set(value) => choose(
            &["dirty", "counts"],
            value,
            "dirty.counts",
            &["all", "tracked"],
        )?,
        DirtyCommand::Status => {
            let word = match settings.dirty {
                versionator_ports::DirtyCounts::All => "all",
                versionator_ports::DirtyCounts::Tracked => "tracked",
            };
            (vec![], vec![format!("dirty.counts: {word}")])
        }
    })
}

// reprise:accept-drift: each setting's command handler: a match over its own commands
fn release(settings: &Settings, command: &ReleaseCommand) -> Result<Change, Error> {
    Ok(match command {
        ReleaseCommand::Branch(value) => choose(
            &["release", "branch"],
            value,
            "release.branch",
            &["create", "none"],
        )?,
        ReleaseCommand::Set { key, value } => {
            let (_, name) = RELEASE_KEYS
                .iter()
                .find(|(word, _)| word == key)
                .ok_or_else(|| {
                    invalid(
                        "release setting",
                        key,
                        &RELEASE_KEYS.map(|(word, _)| word).join(", "),
                    )
                })?;
            (
                vec![ConfigEdit::set(&["release", name], value)],
                vec![format!("release.{name} is now {value}")],
            )
        }
        ReleaseCommand::Status => {
            let release = &settings.release;
            (
                vec![],
                vec![
                    format!(
                        "release.branch: {}",
                        if release.branch { "create" } else { "none" }
                    ),
                    format!("release.branchPrefix: {}", release.branch_prefix),
                    format!("release.tagTemplate: {}", release.tag_template),
                    format!("release.branchTemplate: {}", release.branch_template),
                    format!("release.messageTemplate: {}", release.message_template),
                ],
            )
        }
    })
}

fn update_value(update: &versionator_ports::Update) -> ConfigValue {
    let mut entries = vec![
        ("file".to_string(), text(&update.file)),
        ("path".to_string(), text(&update.path)),
        ("template".to_string(), text(&update.template)),
    ];
    if let Some(format) = &update.format {
        entries.push(("format".to_string(), text(format)));
    }
    ConfigValue::Map(entries)
}

fn write_updates(updates: &[ConfigValue]) -> ConfigEdit {
    ConfigEdit::Set {
        path: vec!["updates".to_string()],
        value: ConfigValue::List(updates.to_vec()),
    }
}

fn updates(settings: &Settings, command: &UpdatesCommand) -> Result<Change, Error> {
    let current: Vec<ConfigValue> = settings.updates.iter().map(update_value).collect();
    Ok(match command {
        UpdatesCommand::List => (
            vec![],
            settings
                .updates
                .iter()
                .enumerate()
                .map(|(index, update)| {
                    format!(
                        "{}: {} {} = {}",
                        index + 1,
                        update.file,
                        update.path,
                        update.template
                    )
                })
                .collect(),
        ),
        UpdatesCommand::Add {
            file,
            path,
            template,
            format,
        } => {
            if let Some(format) = format {
                if !["json", "yaml", "toml"].contains(&format.as_str()) {
                    return Err(invalid("format", format, "json, yaml, toml"));
                }
            }
            let mut all = current;
            all.push(update_value(&versionator_ports::Update {
                file: file.clone(),
                path: path.clone(),
                template: template.clone(),
                format: format.clone(),
            }));
            (
                vec![write_updates(&all)],
                vec![format!("Added update of {path} in {file}")],
            )
        }
        UpdatesCommand::Remove { number } => {
            let gone = index_of("update number", *number, current.len())?;
            let kept = without(current, gone);
            let edit = if kept.is_empty() {
                ConfigEdit::Remove {
                    path: vec!["updates".to_string()],
                }
            } else {
                write_updates(&kept)
            };
            (vec![edit], vec![format!("Removed update {number}")])
        }
    })
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
