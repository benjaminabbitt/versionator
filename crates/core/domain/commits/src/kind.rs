//! The words of the settings, and the kinds of bump.

use std::fmt;
use std::str::FromStr;

use versionator_version::Level;

use crate::Error;

/// What a commit asks of the version. Ordered as Go's was: a higher kind
/// beats a lower one, and `Skip` beats all.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    None,
    Patch,
    Minor,
    Major,
    Skip,
}

impl Kind {
    /// The level of the version this kind bumps; none for `None` and `Skip`.
    pub fn level(self) -> Option<Level> {
        match self {
            Kind::Major => Some(Level::Major),
            Kind::Minor => Some(Level::Minor),
            Kind::Patch => Some(Level::Patch),
            Kind::None | Kind::Skip => None,
        }
    }
}

impl fmt::Display for Kind {
    // reprise:accept-drift: Display of two unrelated enums
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Kind::None => "none",
            Kind::Patch => "patch",
            Kind::Minor => "minor",
            Kind::Major => "major",
            Kind::Skip => "skip",
        })
    }
}

/// Which message forms are read.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Mode {
    /// `+semver:` markers only.
    Semver,
    /// Conventional commits only.
    Conventional,
    /// Both; a marker wins.
    #[default]
    All,
}

impl Mode {
    pub(crate) fn reads_markers(self) -> bool {
        self != Mode::Conventional
    }

    pub(crate) fn reads_conventional(self) -> bool {
        self != Mode::Semver
    }
}

impl FromStr for Mode {
    type Err = Error;

    fn from_str(text: &str) -> Result<Mode, Error> {
        match text {
            "semver" => Ok(Mode::Semver),
            "conventional" => Ok(Mode::Conventional),
            "all" => Ok(Mode::All),
            other => Err(unknown("mode", other)),
        }
    }
}

/// `bump.pre_1_0`: what a breaking change means while the major is 0.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Pre1_0 {
    /// A breaking change bumps the minor and a feature the patch: 0.4.2
    /// does not leap to 1.0.0 by accident.
    #[default]
    Unstable,
    /// SemVer's plain reading: a breaking change is a major.
    Strict,
}

impl FromStr for Pre1_0 {
    type Err = Error;

    fn from_str(text: &str) -> Result<Pre1_0, Error> {
        match text {
            "unstable" => Ok(Pre1_0::Unstable),
            "strict" => Ok(Pre1_0::Strict),
            other => Err(unknown("bump.pre_1_0", other)),
        }
    }
}

fn unknown(setting: &str, value: &str) -> Error {
    Error::UnknownSetting {
        setting: setting.to_string(),
        value: value.to_string(),
    }
}
