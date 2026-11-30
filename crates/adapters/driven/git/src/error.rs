//! Why git could not be asked, or what it said that cannot be used.

use std::fmt;

use coded_diagnostic::{code, Arg, Diagnostic, Report};
use run_within::RunError;

/// This crate's en-US messages, under its package name.
pub const EN_US: (&str, &str) = (
    env!("CARGO_PKG_NAME"),
    include_str!(concat!(env!("OUT_DIR"), "/en-US.ftl")),
);

#[derive(Debug)]
pub enum Error {
    /// The clone has not the history a count needs.
    ShallowClone,
    /// HEAD names no commit.
    NoCommits { dir: String },
    /// git ran and exited with a failure.
    GitFailed {
        command: String,
        dir: String,
        stderr: String,
    },
    /// git's output was not what the command prints.
    GitOutput { command: String, output: String },
    /// git could not be run at all.
    Run(Report),
}

impl Error {
    /// A refusal: the state of the repository is the user's to fix.
    pub fn is_declined(&self) -> bool {
        matches!(self, Error::ShallowClone | Error::NoCommits { .. })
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
            Error::ShallowClone => code!("shallow-clone"),
            Error::NoCommits { .. } => code!("no-commits"),
            Error::GitFailed { .. } => code!("git-failed"),
            Error::GitOutput { .. } => code!("git-output"),
            Error::Run(_) => code!("run-failed"),
        }
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        match self {
            Error::ShallowClone => vec![],
            Error::NoCommits { dir } => vec![("dir", dir.as_str().into())],
            Error::GitFailed {
                command,
                dir,
                stderr,
            } => vec![
                ("command", command.as_str().into()),
                ("dir", dir.as_str().into()),
                ("stderr", stderr.as_str().into()),
            ],
            Error::GitOutput { command, output } => vec![
                ("command", command.as_str().into()),
                ("output", output.as_str().into()),
            ],
            Error::Run(cause) => vec![("cause", Arg::nested(cause))],
        }
    }
}

impl From<Error> for versionator_ports::PortError {
    /// A refusal where the user can fix the repository, a failure otherwise.
    fn from(error: Error) -> versionator_ports::PortError {
        let declined = error.is_declined();
        let cause = Report::of(&error);
        if declined {
            versionator_ports::PortError::declined(cause)
        } else {
            versionator_ports::PortError::failed(cause)
        }
    }
}

impl From<RunError> for Error {
    fn from(error: RunError) -> Error {
        Error::Run(Report::of(&error))
    }
}

/// One value of every error, for the catalog's check.
#[cfg(test)]
pub fn diagnostic_samples() -> Vec<Box<dyn Diagnostic>> {
    use versionator_ports::FixOf;
    let no_commits = Error::NoCommits {
        dir: "/p".to_string(),
    };
    vec![
        FixOf::boxed(&Error::ShallowClone),
        Box::new(Error::ShallowClone),
        FixOf::boxed(&no_commits),
        Box::new(no_commits),
        Box::new(Error::GitFailed {
            command: "status".to_string(),
            dir: "/p".to_string(),
            stderr: "boom".to_string(),
        }),
        Box::new(Error::GitOutput {
            command: "rev-parse".to_string(),
            output: "??".to_string(),
        }),
        Box::new(Error::from(RunError::NotFound {
            program: "git".to_string(),
            source: std::io::Error::from(std::io::ErrorKind::NotFound),
        })),
    ]
}

#[cfg(test)]
#[path = "error.test.rs"]
mod tests;
