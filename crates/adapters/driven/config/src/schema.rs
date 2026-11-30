//! The configuration's two generations as the types they are read as.
//!
//! Generation 0 is the Go program's file: no schema version, camelCase keys.
//! Generation 1 is the current one, word-valued keys under a `schema_version`.
//! A file is read as the generation it declares and carried up in memory;
//! keys neither knows are ignored.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// What a file need not say: serializing leaves out a default.
fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// The Go program's file.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigV0 {
    #[serde(skip_serializing_if = "is_default")]
    pub prefix: Option<String>,
    #[serde(skip_serializing_if = "is_default")]
    pub prerelease: TemplateV0,
    #[serde(skip_serializing_if = "is_default")]
    pub metadata: MetadataV0,
    #[serde(skip_serializing_if = "is_default")]
    pub release: ReleaseV0,
    #[serde(skip_serializing_if = "is_default", rename = "branchVersioning")]
    pub branch_versioning: BranchVersioningV0,
    #[serde(skip_serializing_if = "is_default")]
    pub logging: LoggingV0,
    #[serde(skip_serializing_if = "is_default")]
    pub dirty: DirtyV0,
    #[serde(skip_serializing_if = "is_default")]
    pub custom: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "is_default")]
    pub updates: Vec<UpdateV1>,
}

/// `prerelease:` of the Go file.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TemplateV0 {
    #[serde(skip_serializing_if = "is_default")]
    pub template: Option<String>,
    #[serde(skip_serializing_if = "is_default")]
    pub stable: Option<bool>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReleaseV0 {
    #[serde(skip_serializing_if = "is_default", rename = "createBranch")]
    pub create_branch: Option<bool>,
    #[serde(skip_serializing_if = "is_default", rename = "branchPrefix")]
    pub branch_prefix: Option<String>,
    #[serde(skip_serializing_if = "is_default", rename = "tagTemplate")]
    pub tag_template: Option<String>,
    #[serde(skip_serializing_if = "is_default", rename = "branchTemplate")]
    pub branch_template: Option<String>,
    #[serde(skip_serializing_if = "is_default", rename = "messageTemplate")]
    pub message_template: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BranchVersioningV0 {
    #[serde(skip_serializing_if = "is_default")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "is_default", rename = "mainBranches")]
    pub main_branches: Option<Vec<String>>,
    #[serde(skip_serializing_if = "is_default", rename = "prereleaseTemplate")]
    pub prerelease_template: Option<String>,
    #[serde(skip_serializing_if = "is_default")]
    pub mode: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LoggingV0 {
    #[serde(skip_serializing_if = "is_default")]
    pub output: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MetadataV0 {
    #[serde(skip_serializing_if = "is_default")]
    pub template: Option<String>,
    #[serde(skip_serializing_if = "is_default")]
    pub stable: Option<bool>,
    #[serde(skip_serializing_if = "is_default")]
    pub git: GitV0,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GitV0 {
    #[serde(skip_serializing_if = "is_default", rename = "hashLength")]
    pub hash_length: Option<u64>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DirtyV0 {
    #[serde(skip_serializing_if = "is_default", rename = "ignoreUntracked")]
    pub ignore_untracked: Option<bool>,
}

/// The current file.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigV1 {
    pub schema_version: u32,
    #[serde(skip_serializing_if = "is_default")]
    pub prefix: Option<String>,
    #[serde(skip_serializing_if = "is_default")]
    pub dirty: DirtyV1,
    #[serde(skip_serializing_if = "is_default")]
    pub git: GitV1,
    #[serde(skip_serializing_if = "is_default")]
    pub stamp: StampV1,
    #[serde(skip_serializing_if = "is_default")]
    pub custom: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "is_default")]
    pub bump: BumpV1,
    #[serde(skip_serializing_if = "is_default")]
    pub release: ReleaseV1,
    #[serde(skip_serializing_if = "is_default")]
    pub updates: Vec<UpdateV1>,
    /// What migrating the file from an older generation could not carry
    /// over as it was; never read from or written to a file.
    #[serde(skip)]
    pub notes: Vec<Note>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReleaseV1 {
    /// `create` or `none`.
    #[serde(skip_serializing_if = "is_default")]
    pub branch: Option<String>,
    #[serde(skip_serializing_if = "is_default", rename = "branchPrefix")]
    pub branch_prefix: Option<String>,
    #[serde(skip_serializing_if = "is_default", rename = "tagTemplate")]
    pub tag_template: Option<String>,
    #[serde(skip_serializing_if = "is_default", rename = "branchTemplate")]
    pub branch_template: Option<String>,
    #[serde(skip_serializing_if = "is_default", rename = "messageTemplate")]
    pub message_template: Option<String>,
}

/// One file the version is written into.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateV1 {
    #[serde(skip_serializing_if = "is_default")]
    pub file: String,
    #[serde(skip_serializing_if = "is_default")]
    pub path: String,
    #[serde(skip_serializing_if = "is_default")]
    pub template: String,
    #[serde(skip_serializing_if = "is_default")]
    pub format: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DirtyV1 {
    #[serde(skip_serializing_if = "is_default")]
    pub counts: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GitV1 {
    #[serde(skip_serializing_if = "is_default")]
    pub hash: HashV1,
}

/// A length is read as text so that a word where a number belongs is told
/// apart from a number out of range.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HashV1 {
    #[serde(skip_serializing_if = "is_default")]
    pub short_length: Option<String>,
    #[serde(skip_serializing_if = "is_default")]
    pub medium_length: Option<String>,
}

/// A list given replaces the default rules of its target; none given keeps
/// them.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StampV1 {
    #[serde(skip_serializing_if = "is_default")]
    pub prerelease: Option<Vec<RuleV1>>,
    #[serde(skip_serializing_if = "is_default")]
    pub metadata: Option<Vec<RuleV1>>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RuleV1 {
    #[serde(skip_serializing_if = "is_default")]
    pub when: Vec<String>,
    #[serde(skip_serializing_if = "is_default")]
    pub value: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BumpV1 {
    #[serde(skip_serializing_if = "is_default")]
    pub pre_1_0: Option<String>,
}

impl From<ConfigV0> for ConfigV1 {
    fn from(old: ConfigV0) -> ConfigV1 {
        let mut notes = Vec::new();
        let (prerelease, metadata) = translate_stamp(&old, &mut notes);
        let create = old.release.create_branch;
        ConfigV1 {
            schema_version: 1,
            prefix: old.prefix,
            dirty: DirtyV1 {
                counts: old
                    .dirty
                    .ignore_untracked
                    .map(|ignore| if ignore { "tracked" } else { "all" }.to_string()),
            },
            git: GitV1 {
                hash: HashV1 {
                    short_length: old.metadata.git.hash_length.map(|n| n.to_string()),
                    medium_length: None,
                },
            },
            stamp: StampV1 {
                prerelease,
                metadata,
            },
            custom: old.custom,
            bump: BumpV1::default(),
            release: ReleaseV1 {
                branch: create.map(|c| if c { "create" } else { "none" }.to_string()),
                branch_prefix: old.release.branch_prefix,
                tag_template: old.release.tag_template,
                branch_template: old.release.branch_template,
                message_template: old.release.message_template,
            },
            updates: old.updates,
            notes: {
                if old.logging.output.is_some() {
                    notes.push(Note::KeyDropped {
                        key: "logging.output".to_string(),
                    });
                }
                notes
            },
        }
    }
}

/// The Go templates and branch versioning as stamp rules.
fn translate_stamp(
    old: &ConfigV0,
    notes: &mut Vec<Note>,
) -> (Option<Vec<RuleV1>>, Option<Vec<RuleV1>>) {
    let mut prerelease: Option<Vec<RuleV1>> = None;
    let mut metadata: Option<Vec<RuleV1>> = None;
    for (key, template, stable, slot) in [
        (
            "prerelease",
            &old.prerelease.template,
            old.prerelease.stable,
            &mut prerelease,
        ),
        (
            "metadata",
            &old.metadata.template,
            old.metadata.stable,
            &mut metadata,
        ),
    ] {
        if stable.is_some() {
            notes.push(Note::StableDropped {
                key: format!("{key}.stable"),
            });
        }
        if let Some(template) = template.as_deref().filter(|t| !t.is_empty()) {
            slot.get_or_insert_with(Vec::new).push(rule_of(
                &format!("{key}.template"),
                template,
                vec![],
                notes,
            ));
        }
    }
    branch_rules(&old.branch_versioning, &mut prerelease, notes);
    (prerelease, metadata)
}

fn branch_rules(
    branch: &BranchVersioningV0,
    prerelease: &mut Option<Vec<RuleV1>>,
    notes: &mut Vec<Note>,
) {
    if branch.mode.is_some() {
        notes.push(Note::ModeDropped);
    }
    if branch.enabled != Some(true) {
        if branch.enabled.is_some()
            || branch.main_branches.is_some()
            || branch.prerelease_template.is_some()
        {
            notes.push(Note::KeyDropped {
                key: "branchVersioning".to_string(),
            });
        }
        return;
    }
    let mains = branch
        .main_branches
        .clone()
        .unwrap_or_else(|| ["main", "master", "release/*"].map(str::to_string).to_vec());
    let template = branch
        .prerelease_template
        .as_deref()
        .unwrap_or("{{EscapedBranchName}}-{{CommitsSinceTag}}");
    let when = mains
        .iter()
        .map(|glob| format!("not-branch:{glob}"))
        .collect();
    prerelease.get_or_insert_with(Vec::new).push(rule_of(
        "branchVersioning.prereleaseTemplate",
        template,
        when,
        notes,
    ));
}

fn rule_of(key: &str, template: &str, when: Vec<String>, notes: &mut Vec<Note>) -> RuleV1 {
    let (value, unknown) = translate_template(template);
    if !unknown.is_empty() {
        notes.push(Note::TemplateUnrepresentable {
            key: key.to_string(),
            template: template.to_string(),
            variables: unknown.join(", "),
        });
    }
    RuleV1 { when, value }
}

/// What a rule's value can name, by the Go template variable that did.
const PLACEHOLDERS: &[(&str, &str)] = &[
    ("Hash", "hash"),
    ("ShortHash", "short_hash"),
    ("MediumHash", "medium_hash"),
    ("CommitsSinceTag", "commits_since"),
    ("BranchName", "branch"),
    ("EscapedBranchName", "branch"),
    ("BuildDateTimeCompact", "datetime"),
    ("BuildDateTimeUTC", "datetime"),
    ("hash", "hash"),
    ("short_hash", "short_hash"),
    ("medium_hash", "medium_hash"),
    ("commits_since_tag", "commits_since"),
    ("branch_name", "branch"),
    ("escaped_branch_name", "branch"),
    ("build.date_time_utc", "datetime"),
];

/// `{{Name}}` as `{placeholder}`; the names a rule cannot hold are left out
/// and returned.
fn translate_template(template: &str) -> (String, Vec<String>) {
    let mut out = String::new();
    let mut unknown = Vec::new();
    let mut rest = template;
    while let Some(open) = rest.find("{{") {
        out.push_str(&rest[..open]);
        let after = &rest[open + 2..];
        let Some(close) = after.find("}}") else {
            unknown.push(after.to_string());
            rest = "";
            break;
        };
        let name = after[..close].trim();
        match PLACEHOLDERS.iter().find(|(old, _)| *old == name) {
            Some((_, placeholder)) => {
                out.push('{');
                out.push_str(placeholder);
                out.push('}');
            }
            None => unknown.push(name.to_string()),
        }
        rest = &after[close + 2..];
    }
    out.push_str(rest);
    (out, unknown)
}

/// What migrating from the Go file could not carry over as it was.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Note {
    /// `prerelease.stable` / `metadata.stable`: there is one model.
    StableDropped { key: String },
    /// `branchVersioning.mode`: a branch rule adds to the pre-release.
    ModeDropped,
    /// A template that names what a rule cannot hold.
    TemplateUnrepresentable {
        key: String,
        template: String,
        variables: String,
    },
    /// A key with nothing to become.
    KeyDropped { key: String },
}

#[cfg(test)]
#[path = "schema.test.rs"]
mod tests;
