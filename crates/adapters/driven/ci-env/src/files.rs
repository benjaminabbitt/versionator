use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use coded_diagnostic::Report;
use file_system::{Fs, Open};
use os::Mode;
use versionator_emit::Provider;
use versionator_ports::{CiOutput, PortError, PortResult};

use crate::Error;

/// The files the providers are given by their environment: none outside CI.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Targets {
    pub github_output: Option<PathBuf>,
    pub github_env: Option<PathBuf>,
    pub bash_env: Option<PathBuf>,
}

/// Provider output, appended to the provider's files.
#[derive(Debug)]
pub struct CiFiles<'a> {
    fs: &'a dyn Fs,
    targets: Targets,
}

impl<'a> CiFiles<'a> {
    pub fn new(fs: &'a dyn Fs, targets: Targets) -> CiFiles<'a> {
        CiFiles { fs, targets }
    }

    fn append(&self, variable: &'static str, path: &Path, text: &str) -> PortResult<()> {
        let appended = self
            .fs
            .open(path, Open::Append(Mode::FILE))
            .and_then(|mut file| file.write_all(text.as_bytes()));
        appended.map_err(|cause| {
            PortError::failed(Report::of(&Error::AppendFailed {
                variable,
                path: path.display().to_string(),
                cause: cause.to_string(),
            }))
        })
    }

    fn github(&self, vars: &BTreeMap<String, String>) -> PortResult<Option<String>> {
        let Targets {
            github_output,
            github_env,
            ..
        } = &self.targets;
        if github_output.is_none() && github_env.is_none() {
            return Ok(None);
        }
        if let Some(path) = github_output {
            let text: String = vars
                .iter()
                .map(|(name, value)| format!("{}={value}\n", name.to_lowercase().replace('_', "-")))
                .collect();
            self.append("GITHUB_OUTPUT", path, &text)?;
        }
        if let Some(path) = github_env {
            let text: String = vars
                .iter()
                .map(|(name, value)| format!("{name}={value}\n"))
                .collect();
            self.append("GITHUB_ENV", path, &text)?;
        }
        Ok(Some(format!(
            "Set {} variables in GitHub Actions\n",
            vars.len()
        )))
    }

    fn circleci(&self, vars: &BTreeMap<String, String>) -> PortResult<Option<String>> {
        let Some(path) = &self.targets.bash_env else {
            return Ok(None);
        };
        self.append("BASH_ENV", path, &Provider::Circleci.format(vars))?;
        Ok(Some(format!(
            "Appended {} variables to BASH_ENV\n",
            vars.len()
        )))
    }
}

impl CiOutput for CiFiles<'_> {
    fn deliver(&self, provider: Provider, vars: &BTreeMap<String, String>) -> PortResult<String> {
        let delivered = match provider {
            Provider::Github => self.github(vars)?,
            Provider::Circleci => self.circleci(vars)?,
            _ => None,
        };
        Ok(delivered.unwrap_or_else(|| provider.format(vars)))
    }
}

#[cfg(test)]
#[path = "files.test.rs"]
mod tests;
