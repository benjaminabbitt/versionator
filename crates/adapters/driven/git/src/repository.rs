//! The `Repository` port over the git command line.

use std::path::{Path, PathBuf};

use versionator_emit::Facts;
use versionator_ports::{DirtyCounts, PortError, PortResult, Query, Repository, Snapshot};
use versionator_stamp::{RepoState, UtcDateTime};

use crate::tags::{select, Names, Selection};
use crate::{Error, Git};

fn port(error: Error) -> PortError {
    let declined = error.is_declined();
    let cause = coded_diagnostic::Report::of(&error);
    if declined {
        PortError::declined(cause)
    } else {
        PortError::failed(cause)
    }
}

fn lines(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

impl Git {
    pub(crate) fn toplevel(&self, dir: &Path) -> Result<Option<PathBuf>, Error> {
        Ok(self
            .probe(dir, &["rev-parse", "--show-toplevel"])?
            .ok()
            .map(PathBuf::from))
    }

    fn changes(&self, dir: &Path, dirty: DirtyCounts) -> Result<u64, Error> {
        let untracked = match dirty {
            DirtyCounts::All => "--untracked-files=all",
            DirtyCounts::Tracked => "--untracked-files=no",
        };
        let status = self.ok(dir, &["status", "--porcelain", untracked])?;
        Ok(lines(&status).len() as u64)
    }

    fn commits_since(&self, dir: &Path, selection: &Selection) -> Result<u64, Error> {
        let range = match &selection.latest {
            Some(tag) => format!("refs/tags/{}..HEAD", tag.name),
            None => "HEAD".to_string(),
        };
        let count = self.ok(dir, &["rev-list", "--first-parent", "--count", &range])?;
        count.trim().parse().map_err(|_| Error::GitOutput {
            command: "rev-list --count".to_string(),
            output: count,
        })
    }

    fn author(&self, dir: &Path) -> Result<(UtcDateTime, String, String), Error> {
        let log = self.ok(dir, &["log", "-1", "--format=%ct%n%an%n%ae", "HEAD"])?;
        let bad = || Error::GitOutput {
            command: "log -1".to_string(),
            output: log.clone(),
        };
        let mut parts = log.lines();
        let seconds = parts
            .next()
            .and_then(|s| s.parse::<i64>().ok())
            .ok_or_else(bad)?;
        let date = UtcDateTime::from_unix_seconds(seconds).map_err(|_| bad())?;
        Ok((
            date,
            parts.next().unwrap_or_default().to_string(),
            parts.next().unwrap_or_default().to_string(),
        ))
    }

    fn read(
        &self,
        dir: &Path,
        query: &Query<'_>,
        now: UtcDateTime,
    ) -> Result<Option<Snapshot>, Error> {
        if self.toplevel(dir)?.is_none() {
            return Ok(None);
        }
        let Ok(hash) = self.probe(dir, &["rev-parse", "--verify", "HEAD"])? else {
            return Err(Error::NoCommits {
                dir: dir.display().to_string(),
            });
        };
        let reachable = lines(&self.ok(dir, &["tag", "--list", "--merged", "HEAD"])?);
        let at_head = lines(&self.ok(dir, &["tag", "--points-at", "HEAD"])?);
        let names = Names {
            scope: query.scope,
            prefix: query.prefix,
        };
        let selection = select(names, query.declared, &reachable, &at_head);

        let shallow = self.ok(dir, &["rev-parse", "--is-shallow-repository"])? == "true";
        if shallow && !selection.on_tag {
            return Err(Error::ShallowClone);
        }

        let commits_since = self.commits_since(dir, &selection)?;
        let changes = self.changes(dir, query.dirty)?;
        let branch = self
            .probe(dir, &["symbolic-ref", "--quiet", "--short", "HEAD"])?
            .ok();
        let (commit_date, commit_author, commit_author_email) = self.author(dir)?;
        let source = match &selection.latest {
            Some(tag) => self.ok(
                dir,
                &["rev-list", "-n", "1", &format!("refs/tags/{}", tag.name)],
            )?,
            None => String::new(),
        };

        let state = RepoState {
            on_tag: selection.on_tag,
            dirty: changes > 0,
            commits_since,
            hash: hash.clone(),
            branch: branch.clone(),
            datetime: now,
            latest_tag: selection.latest.as_ref().map(|tag| tag.name.clone()),
            latest_version: selection.latest.as_ref().map(|tag| tag.version.clone()),
        };
        let facts = Facts {
            hash,
            branch: branch.unwrap_or_default(),
            commits_since_tag: selection.latest.as_ref().map(|_| commits_since),
            uncommitted_changes: changes,
            version_source_hash: source,
            commit_author,
            commit_author_email,
            commit_date: Some(commit_date),
            on_tag: selection.on_tag,
            tag_name: selection.at_head.map(|tag| tag.name).unwrap_or_default(),
        };
        Ok(Some(Snapshot { state, facts }))
    }
}

impl Repository for Git {
    fn root(&self, dir: &Path) -> PortResult<Option<PathBuf>> {
        self.toplevel(dir).map_err(port)
    }

    fn snapshot(
        &self,
        dir: &Path,
        query: &Query<'_>,
        now: UtcDateTime,
    ) -> PortResult<Option<Snapshot>> {
        self.read(dir, query, now).map_err(port)
    }
}

#[cfg(test)]
#[path = "repository.test.rs"]
mod tests;

/// The scratch repositories the tests of this crate make.
#[cfg(test)]
#[path = "scratch.test.rs"]
pub(crate) mod tests_support;
