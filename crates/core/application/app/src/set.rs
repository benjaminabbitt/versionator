//! `set`: the VERSION file and the configured updates, written for a version.

use std::path::PathBuf;

use coded_diagnostic::Report;
use versionator_version::Version;

use crate::write::{files_of, version_text};
use crate::{App, Error, Options};

#[derive(Clone, Debug)]
pub struct SetRequest {
    /// The new version, as typed.
    pub version: String,
}

#[derive(Debug)]
pub struct SetDone {
    pub from: Version,
    pub to: Version,
    /// The files written: the updates', then VERSION.
    pub written: Vec<PathBuf>,
    pub warnings: Vec<Report>,
}

impl App<'_> {
    /// Every update is checked against the new version before anything is
    /// written, VERSION included.
    pub fn set(&self, options: Options, request: &SetRequest) -> Result<SetDone, Error> {
        let resolved = self.resolve(options)?;
        let to = Version::parse(&request.version)
            .map_err(|cause| Error::InvalidVersion {
                text: request.version.clone(),
                cause,
            })?
            .with_prefix(None);
        self.write_version(resolved, to, false)
    }

    /// The new version put in place (checked only, on a dry run): the shared
    /// end of `set`, `bump` and `config prerelease`.
    pub(crate) fn write_version(
        &self,
        resolved: crate::resolve::Resolved,
        to: Version,
        dry_run: bool,
    ) -> Result<SetDone, Error> {
        let planned = self.plan_updates(&resolved, &to)?;
        if !dry_run {
            self.write_all(
                &resolved.version_path,
                Some(&version_text(&to)),
                &planned.rewrites,
            )?;
        }
        let mut warnings = resolved.warnings.clone();
        warnings.extend(planned.warnings);
        let mut written = files_of(&planned.rewrites);
        written.push(resolved.version_path.clone());
        Ok(SetDone {
            from: resolved.declared,
            to,
            written,
            warnings,
        })
    }
}

#[cfg(test)]
#[path = "set.test.rs"]
mod tests;
