//! What the commands that write have in common: the version rendered into the
//! configured updates, checked as a whole, then written.

use std::path::{Path, PathBuf};

use coded_diagnostic::Report;
use versionator_emit::{variables, Context, Template};
use versionator_ports::{Rewrite, UpdateRequest};
use versionator_version::Version;

use crate::resolve::Resolved;
use crate::show::deprecations;
use crate::{App, Error};

impl Resolved {
    /// The template variables of `version` as the release names it: its own
    /// parts, no stamp, the repository's facts, the configured prefix.
    pub fn declared_context(&self, version: &Version) -> Context {
        self.context_with_prefix(version, "")
    }

    /// As [`declared_context`](Resolved::declared_context), the prefix being
    /// `fallback` where the configuration names none.
    pub fn context_with_prefix(&self, version: &Version, fallback: &str) -> Context {
        let custom = self.settings.custom.clone();
        let prefix = self.settings.prefix.as_deref().unwrap_or(fallback);
        variables(&self.inputs_of(version, prefix, &custom))
    }

    /// The project's directory: where VERSION is.
    pub fn dir(&self) -> &Path {
        self.version_path.parent().unwrap_or(Path::new("."))
    }
}

/// Text made from a template: the words, and what it noticed.
pub(crate) struct Made {
    pub text: String,
    pub warnings: Vec<Report>,
}

pub(crate) fn render(source: &str, context: &Context) -> Result<Made, Error> {
    let rendered = Template::parse(source)?.render(context)?;
    let warnings = deprecations(&rendered).collect();
    Ok(Made {
        text: rendered.text,
        warnings,
    })
}

/// The files a write changes, as planned: nothing is written until every
/// update has been checked.
pub(crate) struct Planned {
    pub rewrites: Vec<Rewrite>,
    pub warnings: Vec<Report>,
}

impl App<'_> {
    /// The configured updates made for `version`, on the files' text.
    pub(crate) fn plan_updates(
        &self,
        resolved: &Resolved,
        version: &Version,
    ) -> Result<Planned, Error> {
        let context = resolved.declared_context(version);
        let mut requests = Vec::new();
        let mut warnings = Vec::new();
        for update in &resolved.settings.updates {
            let made = render(&update.template, &context)?;
            warnings.extend(made.warnings);
            requests.push(UpdateRequest {
                file: resolved.dir().join(&update.file),
                path: update.path.clone(),
                format: update.format.clone(),
                value: made.text,
            });
        }
        let rewrites = self
            .services
            .updates
            .plan(&requests)?
            .into_iter()
            .filter(|rewrite| rewrite.before != rewrite.after)
            .collect();
        Ok(Planned { rewrites, warnings })
    }

    /// `rewrites` and the VERSION file written; when a write fails, the ones
    /// before it are put back.
    pub(crate) fn write_all(
        &self,
        version_path: &Path,
        version_text: Option<&str>,
        rewrites: &[Rewrite],
    ) -> Result<(), Error> {
        let files = &self.services.text_files;
        let mut done: Vec<&Rewrite> = Vec::new();
        for rewrite in rewrites {
            if let Err(error) = files.write(&rewrite.file, &rewrite.after) {
                self.restore(&done);
                return Err(error.into());
            }
            done.push(rewrite);
        }
        if let Some(text) = version_text {
            if let Err(error) = files.write(version_path, text) {
                self.restore(&done);
                return Err(error.into());
            }
        }
        Ok(())
    }

    fn restore(&self, done: &[&Rewrite]) {
        for rewrite in done {
            // Best effort: the original error is the one to report.
            let _ = self
                .services
                .text_files
                .write(&rewrite.file, &rewrite.before);
        }
    }

    /// `text` written to `path`, which is the working directory's when it is
    /// relative. Returns the path written.
    pub fn write_file(&self, path: &Path, text: &str) -> Result<PathBuf, Error> {
        let full = self.in_cwd(path);
        self.services.text_files.write(&full, text)?;
        Ok(full)
    }

    /// `text` as the command's answer: printed, or written to `output` and
    /// then not printed. Returns what to print and where it was written.
    pub(crate) fn deliver_text(
        &self,
        text: String,
        output: Option<&PathBuf>,
    ) -> Result<(String, Option<PathBuf>), Error> {
        match output {
            Some(path) => Ok((String::new(), Some(self.write_file(path, &text)?))),
            None => Ok((text, None)),
        }
    }

    /// `path` as the working directory sees it, for what is said.
    pub fn shown(&self, path: &Path) -> String {
        path.strip_prefix(&self.cwd)
            .unwrap_or(path)
            .display()
            .to_string()
    }
}

/// The text a VERSION file holds for `version`: bare, one line.
pub(crate) fn version_text(version: &Version) -> String {
    format!("{}\n", version.with_prefix(None))
}

/// The paths of `rewrites`.
pub(crate) fn files_of(rewrites: &[Rewrite]) -> Vec<PathBuf> {
    rewrites
        .iter()
        .map(|rewrite| rewrite.file.clone())
        .collect()
}
