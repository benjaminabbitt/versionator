//! The stamp: the declared version, placed by where HEAD is.
//!
//! On a version tag with a clean tree the stamp is the declared version.
//! Otherwise (ahead of the tag, or dirty on it) it targets the next patch with
//! `dev.<commits since the tag>`, unless the declared version is already a
//! pre-release, in which case the identifiers follow it. Then the template's
//! rules add identifiers. Nothing here reads a clock or git: the state is an
//! argument.

use versionator_version::{Identifier, Level, Prefix, Version};

use crate::rules::Target;
use crate::{Error, Rule, Template, UtcDateTime};

/// The facts of the repository a stamp depends on.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RepoState {
    /// HEAD is the release tag of the declared version.
    pub on_tag: bool,
    /// The tree has changes (as the dirty setting counts them).
    pub dirty: bool,
    /// Commits since the latest tag (as many as there are commits when no
    /// tag exists).
    pub commits_since: u64,
    /// HEAD's full hash.
    pub hash: String,
    pub branch: Option<String>,
    /// When the build is made.
    pub datetime: UtcDateTime,
    pub latest_tag: Option<String>,
}

impl RepoState {
    /// The first 7 characters of the hash.
    pub fn short_hash(&self) -> &str {
        self.prefix_of_hash(7)
    }

    /// The first 12 characters of the hash.
    pub fn medium_hash(&self) -> &str {
        self.prefix_of_hash(12)
    }

    fn prefix_of_hash(&self, length: usize) -> &str {
        self.hash.get(..length).unwrap_or(&self.hash)
    }

    /// The branch with `/` as `-`; empty when HEAD is detached.
    pub fn escaped_branch(&self) -> String {
        self.branch.as_deref().unwrap_or_default().replace('/', "-")
    }
}

/// What the stamp was made from: the facts for a JSON answer.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Parts {
    /// The declared `major.minor.patch[.revision]`.
    pub core: String,
    /// The declared pre-release.
    pub prerelease: String,
    pub on_tag: bool,
    pub dirty: bool,
    pub hash: String,
    pub latest_tag: Option<String>,
    pub commits_since: u64,
}

/// Something the caller should say.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Warning {
    /// The VERSION file carries a prefix; it holds bare SemVer.
    PrefixedVersion { found: String },
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Stamp {
    pub prefix: String,
    /// The stamped version, without a prefix.
    pub version: Version,
    pub parts: Parts,
    pub warnings: Vec<Warning>,
}

impl Stamp {
    /// The prefix and the version: `v1.2.4-dev.5.gabc1234`.
    pub fn text(&self) -> String {
        format!("{}{}", self.prefix, self.version)
    }
}

/// Stamp `declared` (the VERSION file) at `state` (none outside a
/// repository). `prefix` is the configured one: `None` when none is
/// configured (a prefixed VERSION then keeps its own), `Some("")` for no
/// prefix at all.
pub fn stamp(
    declared: &Version,
    prefix: Option<&str>,
    state: Option<&RepoState>,
    template: &Template,
) -> Result<Stamp, Error> {
    let warnings = declared
        .prefix()
        .map(|found| Warning::PrefixedVersion {
            found: found.as_str().to_string(),
        })
        .into_iter()
        .collect();
    let prefix_text = prefix.map(str::to_string).unwrap_or_else(|| {
        declared
            .prefix()
            .map(Prefix::as_str)
            .unwrap_or_default()
            .to_string()
    });
    let mut version = declared.with_prefix(None);

    if let Some(state) = state {
        if (!state.on_tag || state.dirty) && declared.prerelease().is_empty() {
            version = version.increment(Level::Patch);
            version = version
                .with_prerelease_appended(&[
                    identifier("dev")?,
                    identifier(&state.commits_since.to_string())?,
                ])
                .map_err(|cause| invalid("dev", cause))?;
        }
        for rule in template.rules().iter().filter(|rule| rule.holds(state)) {
            version = apply(rule, state, version)?;
        }
    }

    Ok(Stamp {
        prefix: prefix_text,
        version,
        parts: parts(declared, state),
        warnings,
    })
}

fn identifier(text: &str) -> Result<Identifier, Error> {
    Identifier::prerelease(text).map_err(|cause| invalid(text, cause))
}

fn invalid(value: &str, cause: versionator_version::Error) -> Error {
    Error::InvalidIdentifier {
        value: value.to_string(),
        cause,
    }
}

/// `rule`'s identifiers added to `version`; none when the value renders empty.
fn apply(rule: &Rule, state: &RepoState, version: Version) -> Result<Version, Error> {
    let rendered = rule.render(state);
    if rendered.is_empty() {
        return Ok(version);
    }
    match rule.target() {
        Target::Prerelease => {
            let identifiers = rendered
                .split('.')
                .map(identifier)
                .collect::<Result<Vec<_>, _>>()?;
            version
                .with_prerelease_appended(&identifiers)
                .map_err(|cause| invalid(&rendered, cause))
        }
        Target::Metadata => {
            let identifiers = rendered
                .split('.')
                .map(|part| Identifier::metadata(part).map_err(|cause| invalid(part, cause)))
                .collect::<Result<Vec<_>, _>>()?;
            version
                .with_metadata_appended(&identifiers)
                .map_err(|cause| invalid(&rendered, cause))
        }
    }
}

fn parts(declared: &Version, state: Option<&RepoState>) -> Parts {
    Parts {
        core: declared.core_string(),
        prerelease: declared.prerelease_string(),
        on_tag: state.is_some_and(|s| s.on_tag),
        dirty: state.is_some_and(|s| s.dirty),
        hash: state.map(|s| s.hash.clone()).unwrap_or_default(),
        latest_tag: state.and_then(|s| s.latest_tag.clone()),
        commits_since: state.map_or(0, |s| s.commits_since),
    }
}

#[cfg(test)]
#[path = "stamp.test.rs"]
mod tests;
