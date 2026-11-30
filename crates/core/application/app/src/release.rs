//! `release`: VERSION and the configured updates committed, the version
//! tagged, a release branch made, and, for `release push`, all of it pushed.
//!
//! Nothing is amended and no hook is skipped. Every check comes before the
//! first write: the names, the updates, the clean tree, the tag.

use std::cmp::Ordering;
use std::path::PathBuf;

use coded_diagnostic::Report;
use versionator_ports::RefKind;

use crate::resolve::{Resolved, CONFIG_FILE};
use crate::write::{files_of, render};
use crate::{App, Error, Options};

/// What a tag starts with where the configuration names no prefix: the
/// historical `v1.2.3`.
const TAG_PREFIX: &str = "v";

#[derive(Clone, Debug, Default)]
pub struct ReleaseRequest {
    /// The tag's message; the configured template when none.
    pub message: Option<String>,
    /// No release branch, whatever the configuration says.
    pub no_branch: bool,
    /// Move a tag or a branch that is on another commit.
    pub force: bool,
    /// Push the tag and the branch to this remote.
    pub push: Option<String>,
}

#[derive(Debug)]
pub struct Released {
    pub tag: String,
    pub branch: Option<String>,
    /// The tag was already at HEAD: nothing was made.
    pub already: bool,
    /// What was committed, VERSION and the updates that changed.
    pub committed: Vec<PathBuf>,
    /// How many files of the updates were rewritten.
    pub updated: usize,
    pub pushed_to: Option<String>,
    pub warnings: Vec<Report>,
}

/// The names a release makes.
struct Names {
    tag: String,
    branch: Option<String>,
    message: String,
}

impl App<'_> {
    pub fn release(&self, options: Options, request: &ReleaseRequest) -> Result<Released, Error> {
        let resolved = self.resolve(options)?;
        let dir = resolved.dir().to_path_buf();
        if resolved.snapshot.is_none() {
            return Err(Error::NotARepository {
                dir: dir.display().to_string(),
            });
        }
        let (names, mut warnings) = self.names(&resolved, request)?;
        let planned = self.plan_updates(&resolved, &resolved.declared)?;
        warnings.extend(planned.warnings);
        let changes = self.unrelated_changes(&resolved, &planned.rewrites)?;
        if !changes.is_empty() {
            return Err(Error::Dirty {
                files: changes
                    .iter()
                    .map(|path| self.shown(path))
                    .collect::<Vec<_>>()
                    .join(", "),
            });
        }

        let history = self.services.history;
        let head = history.head(&dir)?;
        let modified = self.modified_own_files(&resolved, &planned.rewrites)?;
        let to_commit = !modified.is_empty();
        let tag_at = history.tag_target(&dir, &names.tag)?;
        match &tag_at {
            Some(commit) if *commit == head && !to_commit => {}
            Some(_) if !request.force => {
                return Err(Error::TagExists { name: names.tag });
            }
            Some(_) => {}
            None => self.refuse_if_behind(&resolved)?,
        }
        let branch_at = match &names.branch {
            Some(name) => history.branch_target(&dir, name)?,
            None => None,
        };
        if let (Some(name), Some(commit)) = (&names.branch, &branch_at) {
            if (*commit != head || to_commit) && !request.force {
                return Err(Error::BranchExists { name: name.clone() });
            }
        }

        let already = tag_at.as_deref() == Some(head.as_str()) && !to_commit;
        let mut committed = Vec::new();
        if to_commit {
            self.write_all(&resolved.version_path, None, &planned.rewrites)?;
            committed = modified;
            self.services.publisher.commit(
                &dir,
                &committed,
                &format!("chore(release): {}", names.tag),
            )?;
        }
        let publisher = self.services.publisher;
        let mut made_tag = false;
        if !already {
            publisher.tag(&dir, &names.tag, &names.message, request.force)?;
            made_tag = true;
        }
        let mut made_branch = false;
        if let Some(name) = &names.branch {
            let head_now = history.head(&dir)?;
            if history.branch_target(&dir, name)?.as_deref() != Some(head_now.as_str()) {
                publisher.branch(&dir, name, request.force)?;
                made_branch = true;
            }
        }
        if let Some(remote) = &request.push {
            let tags = vec![names.tag.clone()];
            let branches: Vec<String> = names.branch.iter().cloned().collect();
            if let Err(error) = publisher.push(&dir, remote, &tags, &branches, request.force) {
                let tags: Vec<String> = tags
                    .into_iter()
                    .filter(|_| made_tag && tag_at.is_none())
                    .collect();
                let branches: Vec<String> = branches
                    .into_iter()
                    .filter(|_| made_branch && branch_at.is_none())
                    .collect();
                // Best effort: the push's own error is the one to report.
                let _ = publisher.delete(&dir, &tags, &branches);
                return Err(error.into());
            }
        }
        warnings.splice(0..0, resolved.warnings.clone());
        Ok(Released {
            tag: names.tag,
            branch: names.branch,
            already,
            updated: planned.rewrites.len(),
            committed,
            pushed_to: request.push.clone(),
            warnings,
        })
    }

    /// The tag's, the branch's and the message's text, each checked as git
    /// will take it.
    fn names(
        &self,
        resolved: &Resolved,
        request: &ReleaseRequest,
    ) -> Result<(Names, Vec<Report>), Error> {
        let release = &resolved.settings.release;
        let mut context = resolved.context_with_prefix(&resolved.declared, TAG_PREFIX);
        let mut warnings = Vec::new();
        let scope = resolved.scope.clone();
        let module = scope
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_string();
        // The release's own variables, in the current names and the Go ones.
        for name in ["module_path", "ModulePath"] {
            context.set_text(name, scope.clone());
        }
        for name in ["module_name", "ModuleName"] {
            context.set_text(name, module.clone());
        }
        for name in ["branch_prefix", "BranchPrefix"] {
            context.set_text(name, release.branch_prefix.clone());
        }
        let tag = render(&release.tag_template, &context)?;
        warnings.extend(tag.warnings);
        for name in ["tag", "Tag"] {
            context.set_text(name, tag.text.clone());
        }
        let dir = resolved.dir();
        if !self
            .services
            .history
            .is_valid_name(dir, RefKind::Tag, &tag.text)?
        {
            return Err(Error::InvalidName {
                kind: "tag",
                name: tag.text,
            });
        }
        let branch = if release.branch && !request.no_branch {
            let made = render(&release.branch_template, &context)?;
            warnings.extend(made.warnings);
            if !self
                .services
                .history
                .is_valid_name(dir, RefKind::Branch, &made.text)?
            {
                return Err(Error::InvalidName {
                    kind: "branch",
                    name: made.text,
                });
            }
            Some(made.text)
        } else {
            None
        };
        let message = match &request.message {
            Some(message) => message.clone(),
            None => {
                let made = render(&release.message_template, &context)?;
                warnings.extend(made.warnings);
                made.text
            }
        };
        Ok((
            Names {
                tag: tag.text,
                branch,
                message,
            },
            warnings,
        ))
    }

    /// The changes the tree has besides the files a release writes: VERSION,
    /// the configuration and the files of the updates.
    fn unrelated_changes(
        &self,
        resolved: &Resolved,
        rewrites: &[versionator_ports::Rewrite],
    ) -> Result<Vec<PathBuf>, Error> {
        let mut own: Vec<PathBuf> = resolved
            .settings
            .updates
            .iter()
            .map(|update| resolved.dir().join(&update.file))
            .collect();
        own.extend(files_of(rewrites));
        own.push(resolved.version_path.clone());
        own.push(resolved.dir().join(CONFIG_FILE));
        let changes = self
            .services
            .history
            .changes(resolved.dir(), resolved.settings.dirty)?;
        Ok(changes
            .into_iter()
            .filter(|path| !own.contains(path))
            .collect())
    }

    /// The files a release writes that the tree has changed, or will have
    /// once the updates are written: VERSION and the files of the updates,
    /// the updates' first.
    fn modified_own_files(
        &self,
        resolved: &Resolved,
        rewrites: &[versionator_ports::Rewrite],
    ) -> Result<Vec<PathBuf>, Error> {
        let changes = self
            .services
            .history
            .changes(resolved.dir(), versionator_ports::DirtyCounts::All)?;
        let mut files: Vec<PathBuf> = resolved
            .settings
            .updates
            .iter()
            .map(|update| resolved.dir().join(&update.file))
            .chain(files_of(rewrites))
            .filter(|path| changes.contains(path) || rewrites.iter().any(|r| r.file == *path))
            .collect();
        files.dedup();
        let mut unique: Vec<PathBuf> = Vec::new();
        for file in files {
            if !unique.contains(&file) {
                unique.push(file);
            }
        }
        if changes.contains(&resolved.version_path) {
            unique.push(resolved.version_path.clone());
        }
        Ok(unique)
    }

    /// A release is a version past the latest tag.
    fn refuse_if_behind(&self, resolved: &Resolved) -> Result<(), Error> {
        let latest = resolved.latest();
        match latest {
            Some((tag, version))
                if resolved.declared.precedence_cmp(&version) != Ordering::Greater =>
            {
                Err(Error::BehindTag {
                    version: resolved.declared.to_string(),
                    tag,
                })
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "release.test.rs"]
mod tests;
