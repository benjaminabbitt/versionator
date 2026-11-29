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
            | Error::Emit(
                versionator_emit::Error::UnsupportedFormat { .. }
                | versionator_emit::Error::UnknownProvider { .. },
            )
            | Error::Port(PortError { declined: true, .. }) => Class::Declined,
            Error::BadVersionFile { .. } | Error::Port(_) | Error::Stamp(_) | Error::Emit(_) => {
                Class::Failed
            }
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
            Error::Port(error) => error.cause.code(),
            Error::Stamp(error) => error.code(),
            Error::Emit(error) => error.code(),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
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
        FixOf::boxed(&deprecated),
        Box::new(deprecated),
    ]
}

#[cfg(test)]
#[path = "error.test.rs"]
mod tests;
