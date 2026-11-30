//! `init`: a VERSION file, and with `--config` a configuration to start from.

use std::path::PathBuf;

use versionator_version::Version;

use crate::resolve::CONFIG_FILE;
use crate::write::version_text;
use crate::{App, Error};

/// The version a new project starts at.
const FIRST_VERSION: &str = "0.0.1";

/// A configuration with every key at its default and a word on each.
const CONFIG: &str = "\
schema_version: 1
# Put before the version in tags and in what is printed; empty for none.
prefix: \"\"
# all counts untracked files as changes, tracked only modified ones.
dirty:
  counts: all
# Fields of other files the version is written into on set, bump and release:
# updates:
#   - file: package.json
#     path: version
#     template: \"{{major_minor_patch}}{{prerelease_with_dash}}\"
";

#[derive(Clone, Debug, Default)]
pub struct InitRequest {
    /// Replace files that are there.
    pub force: bool,
    /// The first version; 0.0.1 when none.
    pub version: Option<String>,
    /// Write the configuration file too.
    pub config: bool,
}

impl App<'_> {
    /// The files made, in the working directory.
    pub fn init(&self, request: &InitRequest) -> Result<Vec<PathBuf>, Error> {
        let text = request.version.as_deref().unwrap_or(FIRST_VERSION);
        let version = Version::parse(text).map_err(|cause| Error::InvalidVersion {
            text: text.to_string(),
            cause,
        })?;
        let mut files = vec![(self.cwd.join("VERSION"), version_text(&version))];
        if request.config {
            files.push((self.cwd.join(CONFIG_FILE), CONFIG.to_string()));
        }
        if !request.force {
            for (path, _) in &files {
                if self.services.text_files.exists(path)? {
                    return Err(Error::AlreadyThere {
                        path: self.shown(path),
                    });
                }
            }
        }
        for (path, text) in &files {
            self.services.text_files.write(path, text)?;
        }
        Ok(files.into_iter().map(|(path, _)| path).collect())
    }
}

#[cfg(test)]
#[path = "init.test.rs"]
mod tests;
