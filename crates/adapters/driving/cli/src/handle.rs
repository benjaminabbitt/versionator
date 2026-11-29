//! What each command does with its arguments and its answer.

use std::io::{self, Write};
use std::path::PathBuf;
use std::str::FromStr;

use clap::ArgMatches;
use cli_support::{emit, say_notices, Failure};
use coded_diagnostic::Report;
use presentation::{Catalog, Format};
use versionator_app::{App, CiRequest, EmitRequest, Error, Options, ShowRequest};
use versionator_emit::{Format as EmitFormat, Provider};

use crate::command::{
    EMIT_FORMAT, IGNORE_UNTRACKED, OUTPUT, PREFIX, PROVIDER, SET, TEMPLATE, TEMPLATE_FILE,
};
use crate::error::CliError;
use crate::render::{TextAnswer, VarsAnswer, VersionAnswer};
use crate::PROGRAM;

/// Everything a command needs to answer.
pub(crate) struct Run<'a, 'app> {
    pub app: &'a App<'app>,
    pub matches: &'a ArgMatches,
    pub format: Format,
    pub catalog: &'a Catalog,
}

type Outcome = Result<(), Failure>;

pub(crate) fn app_failure(error: Error) -> Failure {
    let exit = match error.class() {
        versionator_app::Class::Failed => cli_support::Exit::FAILED,
        versionator_app::Class::Declined => cli_support::Exit::REFUSED,
    };
    Failure::new(error, exit)
}

pub(crate) fn write_failure(cause: io::Error) -> Failure {
    Failure::of(CliError::Output {
        cause: cause.to_string(),
    })
}

pub(crate) fn options(matches: &ArgMatches) -> Options {
    Options {
        ignore_untracked: matches.get_flag(IGNORE_UNTRACKED),
    }
}

/// `KEY=VALUE`, split at the first `=`.
fn parse_set(matches: &ArgMatches) -> Result<Vec<(String, String)>, Failure> {
    matches
        .get_many::<String>(SET)
        .into_iter()
        .flatten()
        .map(|argument| {
            argument
                .split_once('=')
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .ok_or_else(|| {
                    app_failure(Error::InvalidSet {
                        argument: argument.clone(),
                    })
                })
        })
        .collect()
}

fn path_of(matches: &ArgMatches, name: &str) -> Option<PathBuf> {
    matches.get_one::<String>(name).map(PathBuf::from)
}

impl Run<'_, '_> {
    pub(crate) fn notices(&self, warnings: &[Report], err: &mut dyn Write) {
        say_notices(warnings, PROGRAM, self.format, self.catalog, err);
    }

    pub(crate) fn answer<T: serde::Serialize>(
        &self,
        out: &mut dyn Write,
        value: &T,
        text: impl FnOnce(&mut dyn Write) -> io::Result<()>,
    ) -> Outcome {
        emit(self.format, out, value, text).map_err(write_failure)
    }

    /// A document: its text under text, the json answer under json; nothing
    /// is printed under text when it was written to a file.
    fn document(&self, out: &mut dyn Write, answer: &TextAnswer) -> Outcome {
        self.answer(out, answer, |out| {
            if answer.text.is_empty() {
                Ok(())
            } else {
                write!(out, "{}", answer.text)
            }
        })
    }

    pub fn version(&self, out: &mut dyn Write, err: &mut dyn Write) -> Outcome {
        let request = ShowRequest {
            template: self.matches.get_one::<String>(TEMPLATE).cloned(),
            set: parse_set(self.matches)?,
        };
        let shown = self
            .app
            .show(options(self.matches), &request)
            .map_err(app_failure)?;
        self.notices(&shown.warnings, err);
        let answer = VersionAnswer::of(&shown.stamp, shown.rendered.clone());
        self.answer(out, &answer, |out| {
            writeln!(
                out,
                "{}",
                shown.rendered.unwrap_or_else(|| shown.stamp.text())
            )
        })
    }

    pub fn vars(&self, out: &mut dyn Write, err: &mut dyn Write) -> Outcome {
        let shown = self.app.vars(options(self.matches)).map_err(app_failure)?;
        self.notices(&shown.warnings, err);
        let answer = VarsAnswer {
            variables: shown.entries.iter().cloned().collect(),
        };
        self.answer(out, &answer, |out| {
            shown
                .entries
                .iter()
                .try_for_each(|(name, value)| writeln!(out, "{name}={value}"))
        })
    }

    pub fn ci(&self, out: &mut dyn Write, err: &mut dyn Write) -> Outcome {
        let provider = self
            .matches
            .get_one::<String>(PROVIDER)
            .map(|name| Provider::from_str(name).map_err(|e| app_failure(Error::from(e))))
            .transpose()?;
        let request = CiRequest {
            provider,
            prefix: self
                .matches
                .get_one::<String>(PREFIX)
                .cloned()
                .unwrap_or_default(),
            output: path_of(self.matches, OUTPUT),
        };
        let shown = self
            .app
            .ci(options(self.matches), &request)
            .map_err(app_failure)?;
        self.notices(&shown.warnings, err);
        self.document(
            out,
            &TextAnswer {
                provider: Some(shown.provider.name()),
                text: shown.text,
                written: shown.written.map(|path| path.display().to_string()),
            },
        )
    }

    pub fn emit(&self, out: &mut dyn Write, err: &mut dyn Write) -> Outcome {
        let format = self
            .matches
            .get_one::<String>(EMIT_FORMAT)
            .map(|name| EmitFormat::from_str(name).map_err(|e| app_failure(Error::from(e))))
            .transpose()?;
        let request = EmitRequest {
            format,
            template: self.matches.get_one::<String>(TEMPLATE).cloned(),
            template_file: path_of(self.matches, TEMPLATE_FILE),
            set: parse_set(self.matches)?,
            output: path_of(self.matches, OUTPUT),
        };
        let emitted = self
            .app
            .emit(options(self.matches), &request)
            .map_err(app_failure)?;
        self.notices(&emitted.warnings, err);
        self.document(
            out,
            &TextAnswer {
                provider: None,
                text: emitted.text,
                written: emitted.written.map(|path| path.display().to_string()),
            },
        )
    }

    pub fn dump(&self, out: &mut dyn Write) -> Outcome {
        let name = self
            .matches
            .get_one::<String>(EMIT_FORMAT)
            .expect("dump requires a format");
        let format = EmitFormat::from_str(name).map_err(|e| app_failure(Error::from(e)))?;
        let dumped = self
            .app
            .dump(format, path_of(self.matches, OUTPUT).as_ref())
            .map_err(app_failure)?;
        self.document(
            out,
            &TextAnswer {
                provider: None,
                text: dumped.text,
                written: dumped.written.map(|path| path.display().to_string()),
            },
        )
    }
}
