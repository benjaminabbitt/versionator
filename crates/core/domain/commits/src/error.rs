//! This crate's errors, and its catalog.

use std::fmt;

use coded_diagnostic::{code, Arg, Diagnostic};

/// This crate's en-US messages, under its package name
/// (`coded_diagnostic::build`).
pub const EN_US: (&str, &str) = (
    env!("CARGO_PKG_NAME"),
    include_str!(concat!(env!("OUT_DIR"), "/en-US.ftl")),
);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Error {
    /// A word that is not one of a setting's values.
    UnknownSetting { setting: String, value: String },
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
            Error::UnknownSetting { .. } => code!("unknown-setting"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        match self {
            Error::UnknownSetting { setting, value } => {
                vec![
                    ("setting", setting.as_str().into()),
                    ("value", value.as_str().into()),
                ]
            }
        }
    }
}

/// One value of every error, for the catalog's check.
#[cfg(test)]
pub fn diagnostic_samples() -> Vec<Box<dyn Diagnostic>> {
    vec![Box::new(Error::UnknownSetting {
        setting: "bump.pre_1_0".to_string(),
        value: "loose".to_string(),
    })]
}

#[cfg(test)]
#[path = "error.test.rs"]
mod tests;
