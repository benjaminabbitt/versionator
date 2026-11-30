//! What every command starts from: the declared version, the settings, the
//! repository's state and the stamp.

use std::path::{Path, PathBuf};

use coded_diagnostic::Report;
use versionator_emit::{ci_branch, Inputs};
use versionator_ports::{DirtyCounts, Query, Settings, Snapshot};
use versionator_stamp::{stamp, Stamp, UtcDateTime};
use versionator_version::Version;

use crate::{App, Error, Options};

/// The configuration file's name.
pub(crate) const CONFIG_FILE: &str = ".versionator.yaml";

pub(crate) struct Resolved {
    pub declared: Version,
    /// The VERSION file.
    pub version_path: PathBuf,
    /// What precedes the prefix in the project's tags.
    pub scope: String,
    pub settings: Settings,
    pub snapshot: Option<Snapshot>,
    pub stamp: Stamp,
    pub now: UtcDateTime,
    pub warnings: Vec<Report>,
}

impl Resolved {
    /// What the template variables are made from, with `custom` set last.
    pub fn inputs<'a>(&'a self, custom: &'a [(String, String)]) -> Inputs<'a> {
        self.inputs_of(&self.stamp.version, &self.stamp.prefix, custom)
    }

    /// The inputs for `version` under `prefix`, with the repository's facts.
    pub fn inputs_of<'a>(
        &'a self,
        version: &'a Version,
        prefix: &'a str,
        custom: &'a [(String, String)],
    ) -> Inputs<'a> {
        Inputs {
            version,
            prefix,
            prerelease: None,
            metadata: None,
            facts: self.snapshot.as_ref().map(|snapshot| &snapshot.facts),
            build: self.now,
            hash_lengths: self.settings.hash_lengths,
            custom,
        }
    }

    /// The latest release tag as git names it, and the version it names.
    pub fn latest(&self) -> Option<(String, Version)> {
        self.snapshot.as_ref().and_then(|snapshot| {
            snapshot
                .state
                .latest_tag
                .clone()
                .zip(snapshot.state.latest_version.clone())
        })
    }

    /// The settings' custom variables, then `set` over them.
    pub fn custom(&self, set: &[(String, String)]) -> Vec<(String, String)> {
        let mut custom = self.settings.custom.clone();
        custom.extend(set.iter().cloned());
        custom
    }
}

/// The project's directory below the repository root, with a trailing slash:
/// what precedes the prefix in the project's tags. None at the root, and
/// outside a repository.
pub(crate) fn scope_of(dir: &Path, root: Option<&Path>) -> String {
    let Some(below) = root.and_then(|root| dir.strip_prefix(root).ok()) else {
        return String::new();
    };
    let names: Vec<String> = below
        .iter()
        .map(|part| part.to_string_lossy().into_owned())
        .collect();
    if names.is_empty() {
        String::new()
    } else {
        format!("{}/", names.join("/"))
    }
}

impl App<'_> {
    pub(crate) fn resolve(&self, options: Options) -> Result<Resolved, Error> {
        let services = &self.services;
        let root: Option<PathBuf> = services.repository.root(&self.cwd)?;
        let path = services
            .version_files
            .find(&self.cwd, root.as_deref())?
            .ok_or_else(|| Error::NoVersionFile {
                dir: self.cwd.display().to_string(),
            })?;
        let text = services.version_files.read(&path)?;
        let declared = Version::parse(&text).map_err(|cause| Error::BadVersionFile {
            path: path.display().to_string(),
            cause,
        })?;
        let dir = path.parent().unwrap_or(&self.cwd).to_path_buf();
        let dir = dir.as_path();

        let loaded = services.config.load(dir)?;
        let mut settings = loaded.settings;
        if options.ignore_untracked {
            settings.dirty = DirtyCounts::Tracked;
        }

        let scope = scope_of(dir, root.as_deref());
        let now = services.clock.now();
        let query = Query {
            declared: &declared,
            prefix: settings.prefix.as_deref(),
            scope: &scope,
            dirty: settings.dirty,
        };
        let mut snapshot = services.repository.snapshot(dir, &query, now)?;
        if let Some(snapshot) = &mut snapshot {
            if snapshot.state.branch.is_none() {
                if let Some(branch) = ci_branch(|name| services.environment.var(name)) {
                    snapshot.facts.branch.clone_from(&branch);
                    snapshot.state.branch = Some(branch);
                }
            }
        }

        let template = settings
            .template
            .clone()
            .with_hash_lengths(settings.hash_lengths);
        let stamped = stamp(
            &declared,
            settings.prefix.as_deref(),
            snapshot.as_ref().map(|snapshot| &snapshot.state),
            &template,
        )?;
        let mut warnings = loaded.warnings;
        warnings.extend(stamped.warnings.iter().map(|w| Report::of(w)));
        Ok(Resolved {
            declared,
            version_path: path.clone(),
            scope,
            settings,
            snapshot,
            stamp: stamped,
            now,
            warnings,
        })
    }
}

#[cfg(test)]
#[path = "resolve.test.rs"]
mod tests;
