//! Why a file could not be read or written.

use std::fmt;

use coded_diagnostic::{code, Arg, Diagnostic};

/// This crate's en-US messages, under its package name.
pub const EN_US: (&str, &str) = (
    env!("CARGO_PKG_NAME"),
    include_str!(concat!(env!("OUT_DIR"), "/en-US.ftl")),
);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Error {
    Read { path: String, cause: String },
    Write { path: String, cause: String },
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
            Error::Read { .. } => code!("read-failed"),
            Error::Write { .. } => code!("write-failed"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        let (Error::Read { path, cause } | Error::Write { path, cause }) = self;
        vec![
            ("path", path.as_str().into()),
            ("cause", cause.as_str().into()),
        ]
    }
}

/// One value of every error, for the catalog's check.
#[cfg(test)]
pub fn diagnostic_samples() -> Vec<Box<dyn Diagnostic>> {
    vec![
        Box::new(Error::Read {
            path: "/p".to_string(),
            cause: "no".to_string(),
        }),
        Box::new(Error::Write {
            path: "/p".to_string(),
            cause: "no".to_string(),
        }),
    ]
}

#[cfg(test)]
#[path = "error.test.rs"]
mod tests;
