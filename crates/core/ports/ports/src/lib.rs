//! The ports the application drives.
//!
//! The domain is pure: it is given the clock's reading, the repository's
//! facts and the environment's variables, and calls none of them. These
//! traits are where the application gets them, from adapters (a system
//! clock, git, the process environment) in a program and from fixed values in
//! a test. A port names domain types and nothing else; its failures are
//! coded reports, so an adapter's own error can be said in the user's
//! language.

use coded_diagnostic::Report;
use versionator_emit::Facts;
use versionator_stamp::{RepoState, UtcDateTime};

/// What a port can fail with.
pub type PortResult<T> = Result<T, Report>;

/// The time of the build.
pub trait Clock {
    fn now(&self) -> UtcDateTime;
}

/// The repository the VERSION file is in.
pub trait Repository {
    /// Where HEAD is, or none outside a repository. `datetime` is the
    /// build's.
    fn state(&self, datetime: UtcDateTime) -> PortResult<Option<RepoState>>;

    /// What the repository says beyond the stamp's facts (the author, the
    /// uncommitted count, the tag at HEAD): the template variables' input.
    fn facts(&self) -> PortResult<Option<Facts>>;

    /// The messages of the commits since the latest version tag, newest
    /// first.
    fn commit_messages_since_tag(&self) -> PortResult<Vec<String>>;
}

/// The process's environment, read once.
pub trait Environment {
    fn var(&self, name: &str) -> Option<String>;
}

#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;
