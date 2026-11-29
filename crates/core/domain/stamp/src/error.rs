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
    /// A date or time field out of its range.
    InvalidDateTime { field: String, value: u64 },
    /// A word that is not a rule condition.
    InvalidCondition { condition: String },
    /// A `{name}` in a rule's value that names nothing a stamp has.
    UnknownPlaceholder { rule: usize, name: String },
    /// A `{` in a rule's value with no `}`.
    UnterminatedPlaceholder { rule: usize },
    /// A rendered value that is not a SemVer identifier.
    InvalidIdentifier {
        value: String,
        cause: versionator_version::Error,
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
        match self {
            Error::InvalidDateTime { .. } => code!("invalid-date-time"),
            Error::InvalidCondition { .. } => code!("invalid-condition"),
            Error::UnknownPlaceholder { .. } => code!("unknown-placeholder"),
            Error::UnterminatedPlaceholder { .. } => code!("unterminated-placeholder"),
            Error::InvalidIdentifier { .. } => code!("invalid-identifier"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        match self {
            Error::InvalidDateTime { field, value } => {
                vec![("field", field.as_str().into()), ("value", (*value).into())]
            }
            Error::InvalidCondition { condition } => vec![("condition", condition.as_str().into())],
            Error::UnknownPlaceholder { rule, name } => {
                vec![("rule", (*rule).into()), ("name", name.as_str().into())]
            }
            Error::UnterminatedPlaceholder { rule } => vec![("rule", (*rule).into())],
            Error::InvalidIdentifier { value, cause } => {
                vec![
                    ("value", value.as_str().into()),
                    ("cause", Arg::nested(cause)),
                ]
            }
        }
    }
}

/// One value of every error, for the catalog's check.
#[cfg(test)]
pub fn diagnostic_samples() -> Vec<Box<dyn Diagnostic>> {
    vec![
        Box::new(Error::InvalidDateTime {
            field: "month".to_string(),
            value: 13,
        }),
        Box::new(Error::InvalidCondition {
            condition: "tag".to_string(),
        }),
        Box::new(Error::UnknownPlaceholder {
            rule: 1,
            name: "nope".to_string(),
        }),
        Box::new(Error::UnterminatedPlaceholder { rule: 0 }),
        Box::new(Error::InvalidIdentifier {
            value: "a_b".to_string(),
            cause: versionator_version::Error::InvalidCharacter {
                section: "pre-release".to_string(),
                character: '_',
            },
        }),
    ]
}

#[cfg(test)]
#[path = "error.test.rs"]
mod tests;
