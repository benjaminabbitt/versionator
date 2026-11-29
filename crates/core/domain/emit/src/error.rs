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
    /// A tag opened with no closing delimiter.
    UnclosedTag { line: usize },
    /// A tag with nothing in it.
    EmptyTag { line: usize },
    /// A section opened and never closed.
    UnclosedSection { name: String, line: usize },
    /// A close with no section open.
    UnexpectedClose { name: String, line: usize },
    /// A close that names another section than the open one.
    MismatchedClose {
        expected: String,
        found: String,
        line: usize,
    },
    /// A delimiter change that is not two delimiters.
    InvalidDelimiters { line: usize },
    /// A `{{> partial}}`: templates have none.
    PartialsUnsupported { name: String, line: usize },
    /// A name the context does not hold.
    UnknownVariable { name: String, line: usize },
    /// A list or a group printed as a value.
    NotText { name: String, line: usize },
    /// A format name that is not one of the templates.
    UnsupportedFormat { format: String, supported: String },
    /// A CI provider that is not one of the formatters.
    UnknownProvider { provider: String, supported: String },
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
            Error::UnclosedTag { .. } => code!("unclosed-tag"),
            Error::EmptyTag { .. } => code!("empty-tag"),
            Error::UnclosedSection { .. } => code!("unclosed-section"),
            Error::UnexpectedClose { .. } => code!("unexpected-close"),
            Error::MismatchedClose { .. } => code!("mismatched-close"),
            Error::InvalidDelimiters { .. } => code!("invalid-delimiters"),
            Error::PartialsUnsupported { .. } => code!("partials-unsupported"),
            Error::UnknownVariable { .. } => code!("unknown-variable"),
            Error::NotText { .. } => code!("not-text"),
            Error::UnsupportedFormat { .. } => code!("unsupported-format"),
            Error::UnknownProvider { .. } => code!("unknown-provider"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        match self {
            Error::UnclosedTag { line }
            | Error::EmptyTag { line }
            | Error::InvalidDelimiters { line } => {
                vec![("line", (*line).into())]
            }
            Error::UnclosedSection { name, line }
            | Error::UnexpectedClose { name, line }
            | Error::PartialsUnsupported { name, line }
            | Error::UnknownVariable { name, line }
            | Error::NotText { name, line } => {
                vec![("line", (*line).into()), ("name", name.as_str().into())]
            }
            Error::MismatchedClose {
                expected,
                found,
                line,
            } => vec![
                ("line", (*line).into()),
                ("expected", expected.as_str().into()),
                ("found", found.as_str().into()),
            ],
            Error::UnsupportedFormat { format, supported } => {
                vec![
                    ("format", format.as_str().into()),
                    ("supported", supported.as_str().into()),
                ]
            }
            Error::UnknownProvider {
                provider,
                supported,
            } => {
                vec![
                    ("provider", provider.as_str().into()),
                    ("supported", supported.as_str().into()),
                ]
            }
        }
    }
}

/// One value of every error, for the catalog's check.
#[cfg(test)]
pub fn diagnostic_samples() -> Vec<Box<dyn Diagnostic>> {
    let s = |text: &str| text.to_string();
    vec![
        Box::new(Error::UnclosedTag { line: 2 }),
        Box::new(Error::EmptyTag { line: 1 }),
        Box::new(Error::UnclosedSection {
            name: s("a"),
            line: 1,
        }),
        Box::new(Error::UnexpectedClose {
            name: s("a"),
            line: 2,
        }),
        Box::new(Error::MismatchedClose {
            expected: s("a"),
            found: s("b"),
            line: 1,
        }),
        Box::new(Error::InvalidDelimiters { line: 1 }),
        Box::new(Error::PartialsUnsupported {
            name: s("part"),
            line: 1,
        }),
        Box::new(Error::UnknownVariable {
            name: s("nope"),
            line: 3,
        }),
        Box::new(Error::NotText {
            name: s("list"),
            line: 1,
        }),
        Box::new(Error::UnsupportedFormat {
            format: s("cobol"),
            supported: s("python, json"),
        }),
        Box::new(Error::UnknownProvider {
            provider: s("travis"),
            supported: s("github, gitlab"),
        }),
    ]
}

#[cfg(test)]
#[path = "error.test.rs"]
mod tests;
