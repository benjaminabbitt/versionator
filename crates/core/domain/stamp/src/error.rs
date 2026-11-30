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
    /// Hash lengths outside 1 to 64, or a short one longer than the medium.
    InvalidHashLength { short: usize, medium: usize },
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
            Error::InvalidHashLength { .. } => code!("invalid-hash-length"),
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
            Error::InvalidHashLength { short, medium } => {
                vec![("short", (*short).into()), ("medium", (*medium).into())]
            }
            Error::InvalidIdentifier { value, cause } => {
                vec![
                    ("value", value.as_str().into()),
                    ("cause", Arg::nested(cause)),
                ]
            }
        }
    }
}

/// Something the caller should say, not a failure.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Warning {
    /// The VERSION file carries a prefix; it holds bare SemVer. `bare` is
    /// what it should hold.
    PrefixedVersion { found: String, bare: String },
    /// The VERSION is behind the latest tag, so the build targets the tag's
    /// next patch.
    BehindTag { version: String, tag: String },
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        coded_diagnostic::display(self, f)
    }
}

impl Diagnostic for Warning {
    fn code(&self) -> &str {
        match self {
            Warning::PrefixedVersion { .. } => code!("prefixed-version"),
            Warning::BehindTag { .. } => code!("behind-tag"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        // reprise:accept-drift: each error type's Diagnostic::args: a match over its own variants
        match self {
            Warning::PrefixedVersion { found, bare } => {
                vec![
                    ("found", found.as_str().into()),
                    ("bare", bare.as_str().into()),
                ]
            }
            Warning::BehindTag { version, tag } => {
                vec![
                    ("version", version.as_str().into()),
                    ("tag", tag.as_str().into()),
                ]
            }
        }
    }
}

/// A warning as its fix message is looked up: the same arguments under the
/// code with `-fix`.
#[cfg(test)]
#[derive(Debug)]
struct FixOf(Warning, String);

#[cfg(test)]
impl fmt::Display for FixOf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        coded_diagnostic::display(self, f)
    }
}

#[cfg(test)]
impl Diagnostic for FixOf {
    fn code(&self) -> &str {
        &self.1
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        self.0.args()
    }
}

/// One value of every error, for the catalog's check.
#[cfg(test)]
pub fn diagnostic_samples() -> Vec<Box<dyn Diagnostic>> {
    let prefixed = || Warning::PrefixedVersion {
        found: "v".to_string(),
        bare: "1.2.3".to_string(),
    };
    let not_ahead = || Warning::BehindTag {
        version: "1.2.0".to_string(),
        tag: "v1.2.3".to_string(),
    };
    let fix = |warning: Warning| -> Box<dyn Diagnostic> {
        let code = format!("{}-fix", warning.code());
        Box::new(FixOf(warning, code))
    };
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
        Box::new(Error::InvalidHashLength {
            short: 0,
            medium: 12,
        }),
        Box::new(prefixed()),
        fix(prefixed()),
        Box::new(not_ahead()),
        fix(not_ahead()),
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
