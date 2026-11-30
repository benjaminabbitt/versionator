//! The ports the application drives.
//!
//! The domain is pure: it is given the clock's reading, the repository's
//! facts, the files' text and the environment's variables, and calls none of
//! them. These traits are where the application gets them: from adapters (a
//! system clock, git, the file system, the process environment) in a program,
//! and from fixed values in a test. A port names domain types and nothing else;
//! its failures are coded reports, so an adapter's own error can be said in the
//! user's language.

mod fix;
mod settings;
mod write;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use coded_diagnostic::Report;
use versionator_emit::{Facts, Provider};
use versionator_stamp::{RepoState, UtcDateTime};
use versionator_version::Version;

pub use fix::FixOf;
pub use settings::{DirtyCounts, Loaded, Release, Settings, Update};
pub use write::{
    ConfigEdit, ConfigEdits, ConfigValue, ConfigWritten, FileUpdates, History, Publisher, RefKind,
    Rewrite, UpdateRequest,
};

/// Why a port could not do what it was asked: a coded report, and whether the
/// command is to be declined (a precondition the user can fix, such as a
/// shallow clone) rather than failed.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PortError {
    pub cause: Report,
    pub declined: bool,
}

impl PortError {
    /// A failure: something went wrong.
    pub fn failed(cause: Report) -> PortError {
        PortError {
            cause,
            declined: false,
        }
    }

    /// A refusal: the state of things is not one to compute from.
    pub fn declined(cause: Report) -> PortError {
        PortError {
            cause,
            declined: true,
        }
    }
}

/// What a port can fail with.
pub type PortResult<T> = Result<T, PortError>;

/// The time of the build.
pub trait Clock {
    fn now(&self) -> UtcDateTime;
}

/// The process's environment, read once.
pub trait Environment {
    fn var(&self, name: &str) -> Option<String>;
}

/// What the repository is asked about a version.
#[derive(Clone, Copy, Debug)]
pub struct Query<'a> {
    /// The version the VERSION file declares: HEAD is on a tag when a release
    /// tag of it is there.
    pub declared: &'a Version,
    /// The configured tag prefix: `None` reads `v`, `V` and none alike.
    pub prefix: Option<&'a str>,
    /// What precedes the prefix in a tag's name: the project's directory
    /// below the repository root with a trailing slash (`tools/`), or none.
    pub scope: &'a str,
    pub dirty: DirtyCounts,
}

/// What the repository says about HEAD.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Snapshot {
    pub state: RepoState,
    pub facts: Facts,
}

/// The repository the VERSION file is in.
pub trait Repository {
    /// The root of the repository `dir` is in, or none outside one.
    fn root(&self, dir: &Path) -> PortResult<Option<PathBuf>>;

    /// Where HEAD is, for the project in `dir`, or none outside a repository.
    /// A shallow clone, or one with no commit, is an error: the version it
    /// would give is wrong.
    fn snapshot(
        &self,
        dir: &Path,
        query: &Query<'_>,
        now: UtcDateTime,
    ) -> PortResult<Option<Snapshot>>;
}

/// The VERSION file.
pub trait VersionFiles {
    /// The nearest VERSION file from `from` upward, through `stop_at`
    /// (inclusive) when it is given. Never creates one.
    fn find(&self, from: &Path, stop_at: Option<&Path>) -> PortResult<Option<PathBuf>>;

    fn read(&self, path: &Path) -> PortResult<String>;
}

/// Plain text files: a template, an output.
pub trait TextFiles {
    fn read(&self, path: &Path) -> PortResult<String>;

    /// Whether a file is at `path`.
    fn exists(&self, path: &Path) -> PortResult<bool>;

    /// `text` written whole to `path`, replacing what was there.
    fn write(&self, path: &Path, text: &str) -> PortResult<()>;
}

/// The configuration file.
pub trait ConfigStore {
    /// The settings of the project in `dir` (the defaults when it has no
    /// configuration file), and what loading them noticed.
    fn load(&self, dir: &Path) -> PortResult<Loaded>;
}

/// Where a CI provider takes the variables.
pub trait CiOutput {
    /// Deliver `vars` the way `provider` takes them (appended to the files
    /// its environment names, or just shown), and return what to print.
    fn deliver(&self, provider: Provider, vars: &BTreeMap<String, String>) -> PortResult<String>;
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
