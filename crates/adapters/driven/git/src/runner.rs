//! git as a program: run in a directory, its output read.

use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use run_within::{run_within, Spec, Within};

use crate::Error;

/// How long one git command may take.
const DEADLINE: Duration = Duration::from_secs(60);

/// The git command line. Its environment is only what it is given, plus the
/// settings that keep its output the same everywhere.
#[derive(Clone, Debug)]
pub struct Git {
    program: OsString,
    env: Vec<(OsString, OsString)>,
}

impl Git {
    /// `program` is git's name or path; `env` is what git is run with
    /// (`PATH` and `HOME` at least).
    pub fn new(program: impl Into<OsString>, env: Vec<(OsString, OsString)>) -> Git {
        Git {
            program: program.into(),
            env,
        }
    }

    /// git's stdout when it succeeds, without its final newline.
    pub(crate) fn ok(&self, dir: &Path, args: &[&str]) -> Result<String, Error> {
        match self.probe(dir, args)? {
            Ok(text) => Ok(text),
            Err(stderr) => Err(Error::GitFailed {
                command: args.join(" "),
                dir: dir.display().to_string(),
                stderr,
            }),
        }
    }

    /// git's stdout exactly as it printed it, when it succeeds.
    pub(crate) fn ok_raw(&self, dir: &Path, args: &[&str]) -> Result<String, Error> {
        match self.probe_raw(dir, args)? {
            Ok(text) => Ok(text),
            Err(stderr) => Err(Error::GitFailed {
                command: args.join(" "),
                dir: dir.display().to_string(),
                stderr,
            }),
        }
    }

    /// git's stdout, or its stderr when it exits with a failure: a question
    /// whose answer may be no.
    pub(crate) fn probe(&self, dir: &Path, args: &[&str]) -> Result<Result<String, String>, Error> {
        Ok(self
            .probe_raw(dir, args)?
            .map(|text| text.strip_suffix('\n').unwrap_or(&text).to_string()))
    }

    fn probe_raw(&self, dir: &Path, args: &[&str]) -> Result<Result<String, String>, Error> {
        let spec = Spec::new(&self.program)
            .args(args)
            .envs(self.env.iter().cloned())
            .envs([("LC_ALL", "C"), ("GIT_TERMINAL_PROMPT", "0")])
            .current_dir(dir);
        let outcome = run_within(&spec, &Within::new(DEADLINE))?;
        let succeeded = !outcome.timed_out && outcome.status.is_some_and(|s| s.success());
        if succeeded {
            Ok(Ok(String::from_utf8_lossy(&outcome.stdout).into_owned()))
        } else if outcome.timed_out {
            Ok(Err("timed out".to_string()))
        } else {
            Ok(Err(text(outcome.stderr)))
        }
    }
}

fn text(bytes: Vec<u8>) -> String {
    let text = String::from_utf8_lossy(&bytes);
    text.strip_suffix('\n').unwrap_or(&text).to_string()
}

#[cfg(test)]
#[path = "runner.test.rs"]
mod tests;
