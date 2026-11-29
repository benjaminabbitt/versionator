//! This crate's errors, and its catalog.

use std::fmt;

use cli_support::{Exit, ExitClass};
use coded_diagnostic::{code, Arg, Diagnostic};
use presentation::Source;

/// This crate's en-US messages, under its package name
/// (`coded_diagnostic::build`).
pub const EN_US: Source = (
    env!("CARGO_PKG_NAME"),
    include_str!(concat!(env!("OUT_DIR"), "/en-US.ftl")),
);

/// Why a call ended without doing what it asked.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CliError {
    /// The parser refused the command line; `message` is its wording.
    Usage { message: String },
    /// The answer could not be written to the terminal or the pipe.
    Output { cause: String },
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        coded_diagnostic::display(self, f)
    }
}

impl std::error::Error for CliError {}

impl Diagnostic for CliError {
    fn code(&self) -> &str {
        match self {
            CliError::Usage { .. } => code!("usage"),
            CliError::Output { .. } => code!("output-failed"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        match self {
            CliError::Usage { message } => vec![("message", message.as_str().into())],
            CliError::Output { cause } => vec![("cause", cause.as_str().into())],
        }
    }
}

impl ExitClass for CliError {
    /// A malformed line is refused (48), never run.
    fn exit(&self) -> Exit {
        match self {
            CliError::Usage { .. } => Exit::usage(true),
            CliError::Output { .. } => Exit::FAILED,
        }
    }
}

/// One value of every error, for the catalog's check.
#[cfg(test)]
pub fn diagnostic_samples() -> Vec<Box<dyn Diagnostic>> {
    vec![
        Box::new(CliError::Usage {
            message: "unexpected argument".to_string(),
        }),
        Box::new(CliError::Output {
            cause: "broken pipe".to_string(),
        }),
    ]
}

#[cfg(test)]
#[path = "error.test.rs"]
mod tests;
