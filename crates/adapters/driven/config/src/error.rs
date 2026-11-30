//! Why the configuration could not be used, and what loading noticed.

use std::fmt;

use coded_diagnostic::{code, Arg, Diagnostic, Report};

use crate::schema::Note;

/// This crate's en-US messages, under its package name.
pub const EN_US: (&str, &str) = (
    env!("CARGO_PKG_NAME"),
    include_str!(concat!(env!("OUT_DIR"), "/en-US.ftl")),
);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Error {
    /// A key whose value is a word of a fixed set, and is not.
    InvalidValue {
        path: String,
        key: &'static str,
        value: String,
        allowed: &'static str,
    },
    /// A key that is a length, and is not a whole number.
    InvalidNumber {
        path: String,
        key: &'static str,
        value: String,
    },
    /// The file does not read as a configuration of any version.
    Unreadable { path: String, cause: Report },
    /// The file is a generation this build does not know.
    TooNew {
        path: String,
        found: u32,
        current: u32,
    },
    /// The file could not be read or written.
    Io { path: String, cause: String },
    /// The file reads, and what it says is refused by the stamp's rules.
    Settings { path: String, cause: Report },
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
            Error::InvalidValue { .. } => code!("invalid-value"),
            Error::InvalidNumber { .. } => code!("invalid-number"),
            Error::Unreadable { .. } => code!("unreadable"),
            Error::TooNew { .. } => code!("too-new"),
            Error::Io { .. } => code!("io-failed"),
            Error::Settings { .. } => code!("settings-refused"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        match self {
            Error::InvalidValue {
                path,
                key,
                value,
                allowed,
            } => vec![
                ("path", path.as_str().into()),
                ("key", (*key).into()),
                ("value", value.as_str().into()),
                ("allowed", (*allowed).into()),
            ],
            Error::InvalidNumber { path, key, value } => vec![
                ("path", path.as_str().into()),
                ("key", (*key).into()),
                ("value", value.as_str().into()),
            ],
            Error::TooNew {
                path,
                found,
                current,
            } => vec![
                ("path", path.as_str().into()),
                ("found", (*found).into()),
                ("current", (*current).into()),
            ],
            Error::Io { path, cause } => {
                vec![
                    ("path", path.as_str().into()),
                    ("cause", cause.as_str().into()),
                ]
            }
            Error::Unreadable { path, cause } | Error::Settings { path, cause } => vec![
                ("path", path.as_str().into()),
                ("cause", Arg::nested(cause)),
            ],
        }
    }
}

/// The old format was read as the current one.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Migrated {
    pub path: String,
    pub from: u32,
    pub to: u32,
}

impl fmt::Display for Migrated {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        coded_diagnostic::display(self, f)
    }
}

impl Diagnostic for Migrated {
    fn code(&self) -> &str {
        code!("migrated")
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        vec![
            ("path", self.path.as_str().into()),
            ("from", self.from.into()),
            ("to", self.to.into()),
        ]
    }
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        coded_diagnostic::display(self, f)
    }
}

impl Diagnostic for Note {
    fn code(&self) -> &str {
        match self {
            Note::StableDropped { .. } => code!("stable-dropped"),
            Note::ModeDropped => code!("mode-dropped"),
            Note::TemplateUnrepresentable { .. } => code!("template-unrepresentable"),
            Note::KeyDropped { .. } => code!("key-dropped"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        match self {
            Note::StableDropped { key } | Note::KeyDropped { key } => {
                vec![("key", key.as_str().into())]
            }
            Note::ModeDropped => vec![],
            Note::TemplateUnrepresentable {
                key,
                template,
                variables,
            } => vec![
                ("key", key.as_str().into()),
                ("template", template.as_str().into()),
                ("variables", variables.as_str().into()),
            ],
        }
    }
}

/// One value of every error and warning, for the catalog's check.
#[cfg(test)]
pub fn diagnostic_samples() -> Vec<Box<dyn Diagnostic>> {
    use versionator_ports::FixOf;
    let unreadable = Error::Unreadable {
        path: "/p".to_string(),
        cause: Report::new("x"),
    };
    let migrated = Migrated {
        path: "/p".to_string(),
        from: 0,
        to: 1,
    };
    let stable = Note::StableDropped {
        key: "prerelease.stable".to_string(),
    };
    let template = Note::TemplateUnrepresentable {
        key: "prerelease.template".to_string(),
        template: "{{X}}".to_string(),
        variables: "X".to_string(),
    };
    let key = Note::KeyDropped {
        key: "logging.output".to_string(),
    };
    vec![
        FixOf::boxed(&stable),
        Box::new(stable),
        FixOf::boxed(&Note::ModeDropped),
        Box::new(Note::ModeDropped),
        FixOf::boxed(&template),
        Box::new(template),
        FixOf::boxed(&key),
        Box::new(key),
        Box::new(Error::InvalidValue {
            path: "/p".to_string(),
            key: "dirty.counts",
            value: "x".to_string(),
            allowed: "all, tracked",
        }),
        Box::new(Error::InvalidNumber {
            path: "/p".to_string(),
            key: "git.hash.short_length",
            value: "x".to_string(),
        }),
        FixOf::boxed(&unreadable),
        Box::new(unreadable),
        Box::new(Error::TooNew {
            path: "/p".to_string(),
            found: 9,
            current: 1,
        }),
        Box::new(Error::Io {
            path: "/p".to_string(),
            cause: "no".to_string(),
        }),
        Box::new(Error::Settings {
            path: "/p".to_string(),
            cause: Report::new("x"),
        }),
        FixOf::boxed(&migrated),
        Box::new(migrated),
    ]
}

#[cfg(test)]
#[path = "error.test.rs"]
mod tests;
