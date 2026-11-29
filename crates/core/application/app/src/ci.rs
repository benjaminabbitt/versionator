//! `output ci`: the version's variables as a CI provider takes them.

use std::path::PathBuf;

use coded_diagnostic::Report;
use versionator_emit::{Provider, Variables};

use crate::resolve::Resolved;
use crate::{App, Error, Options};

#[derive(Clone, Default, Debug)]
pub struct CiRequest {
    /// `--provider`; detected from the CI environment when omitted, else the
    /// shell's.
    pub provider: Option<Provider>,
    /// `--prefix`: put before every variable's name.
    pub prefix: String,
    /// `--output`: write the formatted variables to this file instead of
    /// delivering them as the provider does.
    pub output: Option<PathBuf>,
}

#[derive(Debug)]
pub struct CiShown {
    pub provider: Provider,
    /// What to print.
    pub text: String,
    /// The file written for `--output`.
    pub written: Option<PathBuf>,
    pub warnings: Vec<Report>,
}

/// The standard variables of the stamp.
fn variables_of(resolved: &Resolved) -> Variables {
    let version = &resolved.stamp.version;
    let state = resolved.snapshot.as_ref().map(|snapshot| &snapshot.state);
    let facts = resolved.snapshot.as_ref().map(|snapshot| &snapshot.facts);
    let lengths = resolved.settings.hash_lengths;
    Variables {
        version: resolved.stamp.text(),
        version_semver: version.semver_string(),
        version_core: version.core_string(),
        major: version.major().to_string(),
        minor: version.minor().to_string(),
        patch: version.patch().to_string(),
        revision: version.revision().unwrap_or(0).to_string(),
        prerelease: version.prerelease_string(),
        metadata: version.metadata_string(),
        git_sha: facts.map(|f| f.hash.clone()).unwrap_or_default(),
        git_sha_short: state
            .map(|s| s.short_hash(lengths).to_string())
            .unwrap_or_default(),
        git_branch: facts.map(|f| f.branch.clone()).unwrap_or_default(),
        build_number: state
            .map(|s| s.commits_since.to_string())
            .unwrap_or_default(),
        dirty: state.is_some_and(|s| s.dirty).to_string(),
    }
}

impl App<'_> {
    pub fn ci(&self, options: Options, request: &CiRequest) -> Result<CiShown, Error> {
        let resolved = self.resolve(options)?;
        let provider = request.provider.unwrap_or_else(|| {
            Provider::detect(|name| self.services.environment.var(name)).unwrap_or(Provider::Shell)
        });
        let vars = variables_of(&resolved).to_map(&request.prefix);
        let (text, written) = match &request.output {
            Some(path) => {
                let path = self.in_cwd(path);
                self.services
                    .text_files
                    .write(&path, &provider.format(&vars))?;
                (String::new(), Some(path))
            }
            None => (self.services.ci.deliver(provider, &vars)?, None),
        };
        Ok(CiShown {
            provider,
            text,
            written,
            warnings: resolved.warnings,
        })
    }
}

#[cfg(test)]
#[path = "ci.test.rs"]
mod tests;
