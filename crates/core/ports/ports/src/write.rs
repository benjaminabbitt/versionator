//! The ports that change things: the repository's history, and the files a
//! version is written into.

use std::path::{Path, PathBuf};

use crate::{DirtyCounts, PortResult};

/// What a tag name or a branch name is checked as.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RefKind {
    Tag,
    Branch,
}

/// What the repository is asked, beyond where HEAD is.
pub trait History {
    /// The files the tree has changed (as `dirty` counts them), absolute.
    fn changes(&self, dir: &Path, dirty: DirtyCounts) -> PortResult<Vec<PathBuf>>;

    /// The messages of the commits after `tag` (all of them without one),
    /// newest first.
    fn messages_since(&self, dir: &Path, tag: Option<&str>) -> PortResult<Vec<String>>;

    /// HEAD's full hash.
    fn head(&self, dir: &Path) -> PortResult<String>;

    /// The commit the tag `name` points to, if there is such a tag.
    fn tag_target(&self, dir: &Path, name: &str) -> PortResult<Option<String>>;

    /// The commit the branch `name` points to, if there is such a branch.
    fn branch_target(&self, dir: &Path, name: &str) -> PortResult<Option<String>>;

    /// Whether `name` is a name git takes for a tag or a branch.
    fn is_valid_name(&self, dir: &Path, kind: RefKind, name: &str) -> PortResult<bool>;
}

/// Changes to the repository: never an amend, never a hook skipped.
pub trait Publisher {
    /// A commit of `paths` (their changes, new files included), as a new
    /// commit on HEAD. Returns the new commit's hash.
    fn commit(&self, dir: &Path, paths: &[PathBuf], message: &str) -> PortResult<String>;

    /// An annotated tag `name` at HEAD; `force` moves one that exists.
    fn tag(&self, dir: &Path, name: &str, message: &str, force: bool) -> PortResult<()>;

    /// A branch `name` at HEAD; `force` moves one that exists.
    fn branch(&self, dir: &Path, name: &str, force: bool) -> PortResult<()>;

    /// The tags and branches named, removed.
    fn delete(&self, dir: &Path, tags: &[String], branches: &[String]) -> PortResult<()>;

    /// `tags` and `branches` pushed to `remote` in one atomic push; `force`
    /// replaces refs the remote has.
    fn push(
        &self,
        dir: &Path,
        remote: &str,
        tags: &[String],
        branches: &[String],
        force: bool,
    ) -> PortResult<()>;
}

/// One field of one file the version is written into.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UpdateRequest {
    pub file: PathBuf,
    /// The field, as a dotted path (`package.version`).
    pub path: String,
    /// `json`, `yaml` or `toml`; from the file's name when none.
    pub format: Option<String>,
    pub value: String,
}

/// A file's text before and after the updates.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Rewrite {
    pub file: PathBuf,
    pub before: String,
    pub after: String,
}

/// Structured files edited where they stand, the rest of the text kept.
pub trait FileUpdates {
    /// Every update checked and made on the files' text, nothing written: a
    /// missing file, a field the file does not have, a value the file's
    /// ecosystem refuses, is an error. One rewrite for each file, however
    /// many fields of it change.
    fn plan(&self, requests: &[UpdateRequest]) -> PortResult<Vec<Rewrite>>;
}

/// A value written to the configuration, in no file format.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ConfigValue {
    Text(String),
    List(Vec<ConfigValue>),
    Map(Vec<(String, ConfigValue)>),
}

/// One change to the configuration file.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ConfigEdit {
    /// The value at the key path, made if it is not there.
    Set {
        path: Vec<String>,
        value: ConfigValue,
    },
    /// The key at the path, gone; nothing when it is not there.
    Remove { path: Vec<String> },
}

impl ConfigEdit {
    /// The key path holding the text `value`.
    pub fn set(path: &[&str], value: &str) -> ConfigEdit {
        ConfigEdit::Set {
            path: path.iter().map(|key| key.to_string()).collect(),
            value: ConfigValue::Text(value.to_string()),
        }
    }

    /// The key path gone.
    pub fn remove(path: &[&str]) -> ConfigEdit {
        ConfigEdit::Remove {
            path: path.iter().map(|key| key.to_string()).collect(),
        }
    }
}

/// What a write to the configuration did.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ConfigWritten {
    pub path: PathBuf,
    /// The file did not exist.
    pub created: bool,
    /// The file was an older generation, and is now the current one.
    pub migrated: bool,
}

/// The configuration file, edited where it stands.
pub trait ConfigEdits {
    /// `edits` made to the file in `dir`, which is made when it is not there.
    /// A file of an older generation is carried to the current one first, so
    /// what is written is always the current generation; every comment and
    /// every key the edits do not name stays. The result must be a
    /// configuration the settings accept, or nothing is written.
    fn edit(&self, dir: &Path, edits: &[ConfigEdit]) -> PortResult<ConfigWritten>;
}
