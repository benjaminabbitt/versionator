//! This crate's errors, and its catalog.

use std::fmt;

use coded_diagnostic::{code, Arg, Diagnostic};

/// This crate's en-US messages, under its package name
/// (`coded_diagnostic::build`).
pub const EN_US: (&str, &str) = (
    env!("CARGO_PKG_NAME"),
    include_str!(concat!(env!("OUT_DIR"), "/en-US.ftl")),
);

/// Why a version could not be read or changed.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Error {
    /// The input holds nothing but white space.
    Empty,
    /// A character the grammar does not allow here; `position` counts
    /// characters of the trimmed input from 0.
    UnexpectedCharacter { found: char, position: usize },
    /// The input ends where `expected` is needed.
    UnexpectedEnd { expected: String },
    /// A number (or numeric pre-release identifier) written with a leading
    /// zero.
    LeadingZero { part: String },
    /// An identifier with no characters, in the `section` (`pre-release` or
    /// `metadata`).
    EmptyIdentifier { section: String },
    /// A character outside `[0-9A-Za-z-]` in an identifier.
    InvalidCharacter { section: String, character: char },
    /// A number that does not fit 64 bits.
    NumberTooLarge { number: String },
    /// More than four numbers in the core.
    TooManyComponents,
    /// The input is a version, but not canonical SemVer: it has `reason`.
    NotSemVer { reason: String },
    /// The level is already 0.
    CannotDecrement { level: String },
    /// A prefix other than `v` or `V`.
    InvalidPrefix { prefix: String },
    /// A word that is not a level.
    UnknownLevel { level: String },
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
            Error::Empty => code!("empty"),
            Error::UnexpectedCharacter { .. } => code!("unexpected-character"),
            Error::UnexpectedEnd { .. } => code!("unexpected-end"),
            Error::LeadingZero { .. } => code!("leading-zero"),
            Error::EmptyIdentifier { .. } => code!("empty-identifier"),
            Error::InvalidCharacter { .. } => code!("invalid-character"),
            Error::NumberTooLarge { .. } => code!("number-too-large"),
            Error::TooManyComponents => code!("too-many-components"),
            Error::NotSemVer { .. } => code!("not-semver"),
            Error::CannotDecrement { .. } => code!("cannot-decrement"),
            Error::InvalidPrefix { .. } => code!("invalid-prefix"),
            Error::UnknownLevel { .. } => code!("unknown-level"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        match self {
            Error::Empty | Error::TooManyComponents => vec![],
            Error::UnexpectedCharacter { found, position } => {
                vec![("found", (*found).into()), ("position", (*position).into())]
            }
            Error::UnexpectedEnd { expected } => vec![("expected", expected.as_str().into())],
            Error::LeadingZero { part } => vec![("part", part.as_str().into())],
            Error::EmptyIdentifier { section } => vec![("section", section.as_str().into())],
            Error::InvalidCharacter { section, character } => {
                vec![
                    ("section", section.as_str().into()),
                    ("character", (*character).into()),
                ]
            }
            Error::NumberTooLarge { number } => vec![("number", number.as_str().into())],
            Error::NotSemVer { reason } => vec![("reason", reason.as_str().into())],
            Error::CannotDecrement { level } => vec![("level", level.as_str().into())],
            Error::InvalidPrefix { prefix } => vec![("prefix", prefix.as_str().into())],
            Error::UnknownLevel { level } => vec![("level", level.as_str().into())],
        }
    }
}

/// One value of every error, for the catalog's check.
#[cfg(test)]
pub fn diagnostic_samples() -> Vec<Box<dyn Diagnostic>> {
    let s = |text: &str| text.to_string();
    vec![
        Box::new(Error::Empty),
        Box::new(Error::UnexpectedCharacter {
            found: '*',
            position: 4,
        }),
        Box::new(Error::UnexpectedEnd {
            expected: s("a number"),
        }),
        Box::new(Error::LeadingZero { part: s("01") }),
        Box::new(Error::EmptyIdentifier {
            section: s("pre-release"),
        }),
        Box::new(Error::InvalidCharacter {
            section: s("metadata"),
            character: '_',
        }),
        Box::new(Error::NumberTooLarge {
            number: s("99999999999999999999"),
        }),
        Box::new(Error::TooManyComponents),
        Box::new(Error::NotSemVer {
            reason: s("a prefix"),
        }),
        Box::new(Error::CannotDecrement { level: s("major") }),
        Box::new(Error::InvalidPrefix { prefix: s("x") }),
        Box::new(Error::UnknownLevel { level: s("huge") }),
    ]
}

#[cfg(test)]
#[path = "error.test.rs"]
mod tests;
