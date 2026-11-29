//! The stamp: the declared version, placed by where HEAD is, in the shape
//! setuptools_scm uses, in SemVer form: ordering in the pre-release, identity
//! in the build metadata.
//!
//! On a version tag with a clean tree the stamp is the declared version.
//! Otherwise it is `<target>-dev.<count>+g<hash>`, with `.<datetime>` added to
//! the metadata when the tree is dirty, where:
//!
//! - the target is the declared version when it is ahead of the latest
//!   release tag (or when there is no tag), else the tag's next patch (with a
//!   warning when the version is behind the tag);
//! - the count is the commits since the tag, from the root commit when there
//!   is none, and counts 0 for a dirty tree on the tag;
//! - a declared pre-release keeps its identifiers, and `dev.<count>` follows
//!   them.
//!
//! Only `dev.<count>` orders builds; the hash and the datetime identify them.
//! The template's rules add the metadata, and may add more. Nothing here reads
//! a clock or git: the state is an argument.

use versionator_version::{Identifier, Level, Version};

use crate::rules::Target;
use crate::{Error, HashLengths, Rule, Template, UtcDateTime, Warning};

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
    /// The tag as git names it (`v1.2.3`, `tools/v1.2.3`).
    pub latest_tag: Option<String>,
    /// The version that tag names, without scope or prefix.
    pub latest_version: Option<Version>,
}

impl RepoState {
    /// The hash's first `lengths.short()` characters.
    pub fn short_hash(&self, lengths: HashLengths) -> &str {
        self.prefix_of_hash(lengths.short())
    }

    /// The hash's first `lengths.medium()` characters.
    pub fn medium_hash(&self, lengths: HashLengths) -> &str {
        self.prefix_of_hash(lengths.medium())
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
    /// The version the latest tag names, without scope or prefix.
    pub latest_version: Option<String>,
    pub commits_since: u64,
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
/// configured (a prefixed VERSION then loses its prefix, with a warning),
/// `Some("")` for no prefix at all.
pub fn stamp(
    declared: &Version,
    prefix: Option<&str>,
    state: Option<&RepoState>,
    template: &Template,
) -> Result<Stamp, Error> {
    let mut warnings: Vec<Warning> = declared
        .prefix()
        .map(|found| Warning::PrefixedVersion {
            found: found.as_str().to_string(),
            bare: declared.with_prefix(None).to_string(),
        })
        .into_iter()
        .collect();
    let mut version = declared.with_prefix(None);

    if let Some(state) = state {
        if !state.on_tag || state.dirty {
            version = place(declared, state, version, &mut warnings)?;
        }
        for rule in template.rules().iter().filter(|rule| rule.holds(state)) {
            version = apply(rule, state, template.hash_lengths(), version)?;
        }
    }

    Ok(Stamp {
        prefix: prefix.unwrap_or_default().to_string(),
        version,
        parts: parts(declared, state),
        warnings,
    })
}

/// The version of a build that is not the release: against the latest tag,
/// then `dev.<count>` after its pre-release.
fn place(
    declared: &Version,
    state: &RepoState,
    version: Version,
    warnings: &mut Vec<Warning>,
) -> Result<Version, Error> {
    let dev = [
        identifier("dev")?,
        identifier(&state.commits_since.to_string())?,
    ];
    let tag = state
        .latest_version
        .as_ref()
        .zip(state.latest_tag.as_deref())
        .map(|(version, name)| (name, version.clone()));
    let target = match tag {
        // Equal to a pre-release tag: the pre-release goes on (`rc.1.dev.3`),
        // not the tag's next patch.
        Some((text, tag))
            if declared.precedence_cmp(&tag) != std::cmp::Ordering::Greater
                && !(declared.is_prerelease()
                    && declared.precedence_cmp(&tag) == std::cmp::Ordering::Equal) =>
        {
            if declared.precedence_cmp(&tag) == std::cmp::Ordering::Less {
                warnings.push(Warning::BehindTag {
                    version: declared.to_string(),
                    tag: text.to_string(),
                });
            }
            let next = tag
                .with_prefix(None)
                .without_metadata()
                .increment(Level::Patch);
            next.with_metadata(&declared.metadata_string())
                .map_err(|cause| invalid("metadata", cause))?
        }
        _ => version,
    };
    target
        .with_prerelease_appended(&dev)
        .map_err(|cause| invalid("dev", cause))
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
fn apply(
    rule: &Rule,
    state: &RepoState,
    lengths: HashLengths,
    version: Version,
) -> Result<Version, Error> {
    let rendered = rule.render(state, lengths);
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
        latest_version: state.and_then(|s| s.latest_version.as_ref().map(ToString::to_string)),
        commits_since: state.map_or(0, |s| s.commits_since),
    }
}

#[cfg(test)]
#[path = "stamp.test.rs"]
mod tests;
