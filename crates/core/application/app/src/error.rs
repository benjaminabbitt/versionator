//! This crate's errors and warnings, and its catalog.

use std::fmt;

use coded_diagnostic::{code, Arg, Diagnostic, Report};
use versionator_ports::PortError;

/// This crate's en-US messages, under its package name
/// (`coded_diagnostic::build`).
pub const EN_US: (&str, &str) = (
    env!("CARGO_PKG_NAME"),
    include_str!(concat!(env!("OUT_DIR"), "/en-US.ftl")),
);

/// How a command that could not finish ends: the suite's failure (32-47) or
/// its refusal (48-63).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Failed,
    Declined,
}

/// Why a command did not complete.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Error {
    /// No VERSION file from the directory up to the repository root.
    NoVersionFile { dir: String },
    /// The VERSION file's text is not a version.
    BadVersionFile {
        path: String,
        cause: versionator_version::Error,
    },
    /// A `--set` that is not `KEY=VALUE`.
    InvalidSet { argument: String },
    /// `emit` with nothing to emit.
    EmitNeedsAFormat,
    /// `set`'s argument is not a version.
    InvalidVersion {
        text: String,
        cause: versionator_version::Error,
    },
    /// The command works on a repository and the directory is in none.
    NotARepository { dir: String },
    /// The tree has changes the release would carry along.
    Dirty { files: String },
    /// The VERSION is not past the latest tag.
    BehindTag { version: String, tag: String },
    /// The tag is on another commit.
    TagExists { name: String },
    /// The branch is on another commit.
    BranchExists { name: String },
    /// A name git does not take.
    InvalidName { kind: &'static str, name: String },
    /// A word the command does not take for one of its arguments.
    InvalidArgument {
        name: &'static str,
        value: String,
        allowed: String,
    },
    /// A custom variable that is not set.
    CustomNotFound { key: String },
    /// `init` where the file is already.
    AlreadyThere { path: String },
    /// Nothing can be bumped: the arithmetic of a version failed.
    Version(versionator_version::Error),
    /// A port failed; said as the port said it.
    Port(PortError),
    /// The stamp could not be made; said as the stamp said it.
    Stamp(versionator_stamp::Error),
    /// A template or a format name; said as emit said it.
    Emit(versionator_emit::Error),
}

impl Error {
    pub fn class(&self) -> Class {
        match self {
            Error::NoVersionFile { .. }
            | Error::InvalidSet { .. }
            | Error::EmitNeedsAFormat
            | Error::InvalidVersion { .. }
            | Error::NotARepository { .. }
            | Error::Dirty { .. }
            | Error::BehindTag { .. }
            | Error::TagExists { .. }
            | Error::BranchExists { .. }
            | Error::InvalidName { .. }
            | Error::AlreadyThere { .. }
            | Error::InvalidArgument { .. }
            | Error::CustomNotFound { .. }
            | Error::Emit(
                versionator_emit::Error::UnsupportedFormat { .. }
                | versionator_emit::Error::UnknownProvider { .. },
            )
            | Error::Port(PortError { declined: true, .. }) => Class::Declined,
            Error::BadVersionFile { .. }
            | Error::Version(_)
            | Error::Port(_)
            | Error::Stamp(_)
            | Error::Emit(_) => Class::Failed,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        coded_diagnostic::display(self, f)
    }
}

impl std::error::Error for Error {}

impl Diagnostic for Error {
    fn code(&self) -> &str {
        match self {
            Error::NoVersionFile { .. } => code!("no-version-file"),
            Error::BadVersionFile { .. } => code!("bad-version-file"),
            Error::InvalidSet { .. } => code!("invalid-set"),
            Error::EmitNeedsAFormat => code!("emit-needs-a-format"),
            Error::InvalidVersion { .. } => code!("invalid-version"),
            Error::NotARepository { .. } => code!("not-a-repository"),
            Error::Dirty { .. } => code!("dirty"),
            Error::BehindTag { .. } => code!("behind-tag"),
            Error::TagExists { .. } => code!("tag-exists"),
            Error::BranchExists { .. } => code!("branch-exists"),
            Error::InvalidName { .. } => code!("invalid-name"),
            Error::AlreadyThere { .. } => code!("already-there"),
            Error::InvalidArgument { .. } => code!("invalid-argument"),
            Error::CustomNotFound { .. } => code!("custom-not-found"),
            Error::Version(error) => error.code(),
            Error::Port(error) => error.cause.code(),
            Error::Stamp(error) => error.code(),
            Error::Emit(error) => error.code(),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        // reprise:accept-drift: each error type's Diagnostic::args: a match over its own variants
        match self {
            Error::NoVersionFile { dir } => vec![("dir", dir.as_str().into())],
            Error::BadVersionFile { path, cause } => {
                vec![
                    ("path", path.as_str().into()),
                    ("cause", Arg::nested(cause)),
                ]
            }
            Error::InvalidSet { argument } => vec![("argument", argument.as_str().into())],
            Error::EmitNeedsAFormat => vec![],
            Error::InvalidVersion { text, cause } => {
                vec![
                    ("text", text.as_str().into()),
                    ("cause", Arg::nested(cause)),
                ]
            }
            Error::NotARepository { dir } => vec![("dir", dir.as_str().into())],
            Error::Dirty { files } => vec![("files", files.as_str().into())],
            Error::BehindTag { version, tag } => {
                vec![
                    ("version", version.as_str().into()),
                    ("tag", tag.as_str().into()),
                ]
            }
            Error::TagExists { name } | Error::BranchExists { name } => {
                vec![("name", name.as_str().into())]
            }
            Error::InvalidName { kind, name } => {
                vec![("kind", (*kind).into()), ("name", name.as_str().into())]
            }
            Error::AlreadyThere { path } => vec![("path", path.as_str().into())],
            Error::InvalidArgument {
                name,
                value,
                allowed,
            } => vec![
                ("name", (*name).into()),
                ("value", value.as_str().into()),
                ("allowed", allowed.as_str().into()),
            ],
            Error::CustomNotFound { key } => vec![("key", key.as_str().into())],
            Error::Version(error) => error.args(),
            Error::Port(error) => error.cause.args(),
            Error::Stamp(error) => error.args(),
            Error::Emit(error) => error.args(),
        }
    }
}

impl From<PortError> for Error {
    fn from(error: PortError) -> Error {
        Error::Port(error)
    }
}

impl From<versionator_stamp::Error> for Error {
    fn from(error: versionator_stamp::Error) -> Error {
        Error::Stamp(error)
    }
}

impl From<versionator_emit::Error> for Error {
    fn from(error: versionator_emit::Error) -> Error {
        Error::Emit(error)
    }
}

/// Something a command noticed and went on.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Warning {
    /// A template used an old variable name.
    DeprecatedVariable { old: String, new: String },
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        coded_diagnostic::display(self, f)
    }
}

impl Diagnostic for Warning {
    fn code(&self) -> &str {
        match self {
            Warning::DeprecatedVariable { .. } => code!("deprecated-variable"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        match self {
            Warning::DeprecatedVariable { old, new } => {
                vec![("old", old.as_str().into()), ("new", new.as_str().into())]
            }
        }
    }
}

impl Warning {
    pub fn report(&self) -> Report {
        Report::of(self)
    }
}

/// One value of every error and warning of this crate's own, for the
/// catalog's check (the ones it only passes through are their crates').
#[cfg(test)]
pub fn diagnostic_samples() -> Vec<Box<dyn Diagnostic>> {
    use versionator_ports::FixOf;
    let no_version = Error::NoVersionFile {
        dir: "/p".to_string(),
    };
    let not_repo = Error::NotARepository {
        dir: "/p".to_string(),
    };
    let dirty = Error::Dirty {
        files: "a, b".to_string(),
    };
    let behind = Error::BehindTag {
        version: "1.0.0".to_string(),
        tag: "v1.2.0".to_string(),
    };
    let tag_exists = Error::TagExists {
        name: "v1".to_string(),
    };
    let branch_exists = Error::BranchExists {
        name: "b".to_string(),
    };
    let custom = Error::CustomNotFound {
        key: "K".to_string(),
    };
    let already = Error::AlreadyThere {
        path: "/p/VERSION".to_string(),
    };
    let deprecated = Warning::DeprecatedVariable {
        old: "Major".to_string(),
        new: "major".to_string(),
    };
    vec![
        FixOf::boxed(&no_version),
        Box::new(no_version),
        Box::new(Error::BadVersionFile {
            path: "/p/VERSION".to_string(),
            cause: versionator_version::Error::Empty,
        }),
        Box::new(Error::InvalidSet {
            argument: "x".to_string(),
        }),
        Box::new(Error::EmitNeedsAFormat),
        Box::new(Error::InvalidVersion {
            text: "1.0.*".to_string(),
            cause: versionator_version::Error::Empty,
        }),
        FixOf::boxed(&not_repo),
        Box::new(not_repo),
        FixOf::boxed(&dirty),
        Box::new(dirty),
        FixOf::boxed(&behind),
        Box::new(behind),
        FixOf::boxed(&tag_exists),
        Box::new(tag_exists),
        FixOf::boxed(&branch_exists),
        Box::new(branch_exists),
        Box::new(Error::InvalidName {
            kind: "tag",
            name: "a b".to_string(),
        }),
        Box::new(Error::InvalidArgument {
            name: "prefix",
            value: "x".to_string(),
            allowed: "v, V".to_string(),
        }),
        FixOf::boxed(&custom),
        Box::new(custom),
        FixOf::boxed(&already),
        Box::new(already),
        FixOf::boxed(&deprecated),
        Box::new(deprecated),
    ]
}

#[cfg(test)]
#[path = "error.test.rs"]
mod tests;
