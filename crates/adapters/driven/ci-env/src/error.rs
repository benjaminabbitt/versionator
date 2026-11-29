//! Why a provider's file could not be appended to.

use std::fmt;

use coded_diagnostic::{code, Arg, Diagnostic};

/// This crate's en-US messages, under its package name.
pub const EN_US: (&str, &str) = (
    env!("CARGO_PKG_NAME"),
    include_str!(concat!(env!("OUT_DIR"), "/en-US.ftl")),
);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Error {
    /// The file `variable` names could not be appended to.
    AppendFailed {
        variable: &'static str,
        path: String,
        cause: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        coded_diagnostic::display(self, f)
    }
}

impl std::error::Error for Error {}

impl Diagnostic for Error {
    fn code(&self) -> &str {
        code!("append-failed")
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        let Error::AppendFailed {
            variable,
            path,
            cause,
        } = self;
        vec![
            ("variable", (*variable).into()),
            ("path", path.as_str().into()),
            ("cause", cause.as_str().into()),
        ]
    }
}

/// One value of every error, for the catalog's check.
#[cfg(test)]
pub fn diagnostic_samples() -> Vec<Box<dyn Diagnostic>> {
    vec![Box::new(Error::AppendFailed {
        variable: "GITHUB_ENV",
        path: "/p".to_string(),
        cause: "no".to_string(),
    })]
}

#[cfg(test)]
#[path = "error.test.rs"]
mod tests;
