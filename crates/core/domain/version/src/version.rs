//! A version: `[prefix]major.minor.patch[.revision][-prerelease][+metadata]`.

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use crate::{Error, Identifier};

/// The prefix a version may carry: `v` or `V`, as in Go modules, npm and git
/// tags.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Prefix {
    Lower,
    Upper,
}

impl Prefix {
    pub fn as_str(self) -> &'static str {
        match self {
            Prefix::Lower => "v",
            Prefix::Upper => "V",
        }
    }

    pub fn parse(text: &str) -> Result<Prefix, Error> {
        match text {
            "v" => Ok(Prefix::Lower),
            "V" => Ok(Prefix::Upper),
            other => Err(Error::InvalidPrefix {
                prefix: other.to_string(),
            }),
        }
    }
}

/// How many numbers the input gave.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    /// Major, minor and patch.
    SemVer,
    /// Only a major, or a major and a minor: the rest read as 0.
    Partial,
    /// Four numbers, the fourth a revision (Microsoft assembly versions).
    Assembly,
}

/// The part of the core a change names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Major,
    Minor,
    Patch,
}

impl fmt::Display for Level {
    // reprise:accept-drift: Display of two unrelated enums
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Level::Major => "major",
            Level::Minor => "minor",
            Level::Patch => "patch",
        })
    }
}

impl FromStr for Level {
    type Err = Error;

    fn from_str(text: &str) -> Result<Level, Error> {
        match text {
            "major" => Ok(Level::Major),
            "minor" => Ok(Level::Minor),
            "patch" => Ok(Level::Patch),
            other => Err(Error::UnknownLevel {
                level: other.to_string(),
            }),
        }
    }
}

/// A version, as the VERSION file holds one. Equality sees every part;
/// [`Version::precedence_cmp`] is SemVer's ordering.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Version {
    pub(crate) prefix: Option<Prefix>,
    pub(crate) major: u64,
    pub(crate) minor: u64,
    pub(crate) patch: u64,
    pub(crate) revision: Option<u64>,
    pub(crate) partial: bool,
    pub(crate) prerelease: Vec<Identifier>,
    pub(crate) metadata: Vec<Identifier>,
}

fn join(identifiers: &[Identifier]) -> String {
    identifiers
        .iter()
        .map(Identifier::as_str)
        .collect::<Vec<_>>()
        .join(".")
}

/// Go's `strconv.Atoi`: an optional sign and digits that fit an `i64`.
fn atoi(text: &str) -> Option<i64> {
    text.parse::<i64>().ok()
}

impl Version {
    /// `major.minor.patch`, with no prefix, pre-release or metadata.
    pub fn new(major: u64, minor: u64, patch: u64) -> Version {
        Version {
            prefix: None,
            major,
            minor,
            patch,
            revision: None,
            partial: false,
            prerelease: Vec::new(),
            metadata: Vec::new(),
        }
    }

    pub fn prefix(&self) -> Option<Prefix> {
        self.prefix
    }

    pub fn major(&self) -> u64 {
        self.major
    }

    pub fn minor(&self) -> u64 {
        self.minor
    }

    pub fn patch(&self) -> u64 {
        self.patch
    }

    pub fn revision(&self) -> Option<u64> {
        self.revision
    }

    pub fn prerelease(&self) -> &[Identifier] {
        &self.prerelease
    }

    pub fn metadata(&self) -> &[Identifier] {
        &self.metadata
    }

    pub fn form(&self) -> Form {
        if self.revision.is_some() {
            Form::Assembly
        } else if self.partial {
            Form::Partial
        } else {
            Form::SemVer
        }
    }

    pub fn is_prerelease(&self) -> bool {
        !self.prerelease.is_empty()
    }

    pub fn has_metadata(&self) -> bool {
        !self.metadata.is_empty()
    }

    /// `major.minor.patch[.revision]`.
    pub fn core_string(&self) -> String {
        let core = format!("{}.{}.{}", self.major, self.minor, self.patch);
        match self.revision {
            Some(revision) => format!("{core}.{revision}"),
            None => core,
        }
    }

    /// `major.minor`.
    pub fn major_minor_string(&self) -> String {
        format!("{}.{}", self.major, self.minor)
    }

    /// `major.minor.patch.revision`, the revision 0 when there is none.
    pub fn assembly_string(&self) -> String {
        format!(
            "{}.{}.{}.{}",
            self.major,
            self.minor,
            self.patch,
            self.revision.unwrap_or(0)
        )
    }

    pub fn prerelease_string(&self) -> String {
        join(&self.prerelease)
    }

    pub fn metadata_string(&self) -> String {
        join(&self.metadata)
    }

    /// The core and the pre-release: `1.2.3-rc.1`.
    pub fn semver_string(&self) -> String {
        let mut text = self.core_string();
        if self.is_prerelease() {
            text.push('-');
            text.push_str(&self.prerelease_string());
        }
        text
    }

    /// With the prefix it was read with: `v1.2.3-rc.1+b`.
    pub fn prefixed_string(&self) -> String {
        format!("{}{}", self.prefix.map_or("", Prefix::as_str), self)
    }

    /// The first pre-release part that is not a number, else the whole
    /// pre-release; empty when there is none (`alpha` of `alpha.5`).
    pub fn prerelease_label(&self) -> String {
        self.prerelease
            .iter()
            .find(|part| atoi(part.as_str()).is_none())
            .map_or_else(
                || self.prerelease_string(),
                |part| part.as_str().to_string(),
            )
    }

    /// The last pre-release part that is a number (`5` of `alpha.5`).
    pub fn prerelease_number(&self) -> Option<i64> {
        self.prerelease
            .iter()
            .rev()
            .find_map(|part| atoi(part.as_str()))
    }

    /// SemVer's ordering (item 11): the numbers, then the pre-release (a
    /// release is above its pre-releases); metadata and the prefix are
    /// ignored; a missing revision is 0.
    pub fn precedence_cmp(&self, other: &Version) -> Ordering {
        let numbers = |v: &Version| (v.major, v.minor, v.patch, v.revision.unwrap_or(0));
        numbers(self).cmp(&numbers(other)).then_with(|| {
            match (self.prerelease.is_empty(), other.prerelease.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => compare_identifiers(&self.prerelease, &other.prerelease),
            }
        })
    }

    /// One level up: what is below it is reset, the revision (when there is
    /// one) to 0, and the pre-release cleared. The metadata and the prefix
    /// stay. Past `u64::MAX` the number stays there.
    pub fn increment(&self, level: Level) -> Version {
        let mut next = self.reset_below(level);
        match level {
            Level::Major => next.major = self.major.saturating_add(1),
            Level::Minor => next.minor = self.minor.saturating_add(1),
            Level::Patch => next.patch = self.patch.saturating_add(1),
        }
        next.prerelease.clear();
        next
    }

    /// One level down, with what is below it reset; the pre-release stays.
    /// A level already 0 cannot go down.
    pub fn decrement(&self, level: Level) -> Result<Version, Error> {
        let current = match level {
            Level::Major => self.major,
            Level::Minor => self.minor,
            Level::Patch => self.patch,
        };
        let Some(lower) = current.checked_sub(1) else {
            return Err(Error::CannotDecrement {
                level: level.to_string(),
            });
        };
        let mut next = self.reset_below(level);
        match level {
            Level::Major => next.major = lower,
            Level::Minor => next.minor = lower,
            Level::Patch => next.patch = lower,
        }
        Ok(next)
    }

    /// A copy whose parts below `level` are 0, the revision 0 when it is set,
    /// and which is no longer partial.
    fn reset_below(&self, level: Level) -> Version {
        let mut next = self.clone();
        next.partial = false;
        if level == Level::Major {
            next.minor = 0;
        }
        if level != Level::Patch {
            next.patch = 0;
        }
        if next.revision.is_some() {
            next.revision = Some(0);
        }
        next
    }

    pub fn with_prefix(&self, prefix: Option<Prefix>) -> Version {
        Version {
            prefix,
            ..self.clone()
        }
    }

    /// The pre-release replaced by `text`, dot-separated; empty clears it.
    pub fn with_prerelease(&self, text: &str) -> Result<Version, Error> {
        Ok(Version {
            prerelease: Identifier::prerelease_list(text)?,
            ..self.clone()
        })
    }

    /// The metadata replaced by `text`, dot-separated; empty clears it.
    pub fn with_metadata(&self, text: &str) -> Result<Version, Error> {
        Ok(Version {
            metadata: Identifier::metadata_list(text)?,
            ..self.clone()
        })
    }

    pub fn without_prerelease(&self) -> Version {
        Version {
            prerelease: Vec::new(),
            ..self.clone()
        }
    }

    pub fn without_metadata(&self) -> Version {
        Version {
            metadata: Vec::new(),
            ..self.clone()
        }
    }

    // reprise:accept-drift: the pre-release and metadata lists are parallel fields of Version with different identifier rules
    /// `identifiers` after the pre-release there is, each held to the
    /// pre-release's rules.
    pub fn with_prerelease_appended(&self, identifiers: &[Identifier]) -> Result<Version, Error> {
        let mut prerelease = self.prerelease.clone();
        for identifier in identifiers {
            prerelease.push(Identifier::prerelease(identifier.as_str())?);
        }
        Ok(Version {
            prerelease,
            ..self.clone()
        })
    }

    // reprise:accept-drift: the pre-release and metadata lists are parallel fields of Version with different identifier rules
    /// `identifiers` after the metadata there is.
    pub fn with_metadata_appended(&self, identifiers: &[Identifier]) -> Result<Version, Error> {
        let mut metadata = self.metadata.clone();
        for identifier in identifiers {
            metadata.push(Identifier::metadata(identifier.as_str())?);
        }
        Ok(Version {
            metadata,
            ..self.clone()
        })
    }
}

fn compare_identifiers(a: &[Identifier], b: &[Identifier]) -> Ordering {
    a.iter()
        .zip(b)
        .map(|(x, y)| x.precedence_cmp(y))
        .find(|order| *order != Ordering::Equal)
        .unwrap_or_else(|| a.len().cmp(&b.len()))
}

/// The version without its prefix: `1.2.3-rc.1+b`.
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.core_string())?;
        if self.is_prerelease() {
            write!(f, "-{}", self.prerelease_string())?;
        }
        if self.has_metadata() {
            write!(f, "+{}", self.metadata_string())?;
        }
        Ok(())
    }
}

impl FromStr for Version {
    type Err = Error;

    fn from_str(text: &str) -> Result<Version, Error> {
        Version::parse(text)
    }
}

#[cfg(test)]
#[path = "version.test.rs"]
mod tests;
