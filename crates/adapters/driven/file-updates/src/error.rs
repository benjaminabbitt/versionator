//! Why an update cannot be made.

use std::fmt;

use coded_diagnostic::{code, Arg, Diagnostic, Report};

/// This crate's en-US messages, under its package name.
pub const EN_US: (&str, &str) = (
    env!("CARGO_PKG_NAME"),
    include_str!(concat!(env!("OUT_DIR"), "/en-US.ftl")),
);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Error {
    FileNotFound {
        file: String,
    },
    PathNotFound {
        file: String,
        path: String,
    },
    BadPath {
        path: String,
        cause: String,
    },
    UnknownFormat {
        file: String,
    },
    BadCargoVersion {
        file: String,
        value: String,
    },
    Unreadable {
        file: String,
        format: String,
        cause: Report,
    },
}

impl Error {
    /// What the user can correct: the configuration or the file.
    pub fn is_declined(&self) -> bool {
        !matches!(self, Error::Unreadable { .. })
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
            Error::FileNotFound { .. } => code!("file-not-found"),
            Error::PathNotFound { .. } => code!("path-not-found"),
            Error::BadPath { .. } => code!("bad-path"),
            Error::UnknownFormat { .. } => code!("unknown-format"),
            Error::BadCargoVersion { .. } => code!("bad-cargo-version"),
            Error::Unreadable { .. } => code!("unreadable"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        match self {
            Error::FileNotFound { file } | Error::UnknownFormat { file } => {
                vec![("file", file.as_str().into())]
            }
            Error::PathNotFound { file, path } => {
                vec![
                    ("file", file.as_str().into()),
                    ("path", path.as_str().into()),
                ]
            }
            Error::BadPath { path, cause } => {
                vec![
                    ("path", path.as_str().into()),
                    ("cause", cause.as_str().into()),
                ]
            }
            Error::BadCargoVersion { file, value } => {
                vec![
                    ("file", file.as_str().into()),
                    ("value", value.as_str().into()),
                ]
            }
            Error::Unreadable {
                file,
                format,
                cause,
            } => vec![
                ("file", file.as_str().into()),
                ("format", format.as_str().into()),
                ("cause", Arg::nested(cause)),
            ],
        }
    }
}

/// One value of every error, for the catalog's check.
#[cfg(test)]
pub fn diagnostic_samples() -> Vec<Box<dyn Diagnostic>> {
    use versionator_ports::FixOf;
    let not_found = Error::FileNotFound {
        file: "a".to_string(),
    };
    let path = Error::PathNotFound {
        file: "a".to_string(),
        path: "p".to_string(),
    };
    let format = Error::UnknownFormat {
        file: "a".to_string(),
    };
    let cargo = Error::BadCargoVersion {
        file: "a".to_string(),
        value: "1.2.3.4".to_string(),
    };
    vec![
        FixOf::boxed(&not_found),
        Box::new(not_found),
        FixOf::boxed(&path),
        Box::new(path),
        Box::new(Error::BadPath {
            path: "[".to_string(),
            cause: "x".to_string(),
        }),
        FixOf::boxed(&format),
        Box::new(format),
        FixOf::boxed(&cargo),
        Box::new(cargo),
        Box::new(Error::Unreadable {
            file: "a".to_string(),
            format: "json".to_string(),
            cause: Report::new("x"),
        }),
    ]
}

#[cfg(test)]
#[path = "error.test.rs"]
mod tests;
