//! The `History` and `Publisher` ports over the git command line.
//!
//! Tag and branch names reach git as full refs (`refs/tags/<name>`) or after
//! `--`, never where git would read them as an option.

use std::path::{Path, PathBuf};

use coded_diagnostic::Report;
use versionator_ports::{DirtyCounts, History, PortError, PortResult, Publisher, RefKind};

use crate::{Error, Git};

fn port(error: Error) -> PortError {
    let declined = error.is_declined();
    let cause = Report::of(&error);
    if declined {
        PortError::declined(cause)
    } else {
        PortError::failed(cause)
    }
}

fn tag_ref(name: &str) -> String {
    format!("refs/tags/{name}")
}

fn branch_ref(name: &str) -> String {
    format!("refs/heads/{name}")
}

impl Git {
    fn target(&self, dir: &Path, full_ref: &str) -> Result<Option<String>, Error> {
        let commit = format!("{full_ref}^{{commit}}");
        Ok(self
            .probe(dir, &["rev-parse", "--verify", "--quiet", &commit])?
            .ok())
    }

    fn top(&self, dir: &Path) -> Result<PathBuf, Error> {
        self.toplevel(dir)?.ok_or_else(|| Error::GitFailed {
            command: "rev-parse --show-toplevel".to_string(),
            dir: dir.display().to_string(),
            stderr: "not a repository".to_string(),
        })
    }

    fn changed_files(&self, dir: &Path, dirty: DirtyCounts) -> Result<Vec<PathBuf>, Error> {
        let untracked = match dirty {
            DirtyCounts::All => "--untracked-files=all",
            DirtyCounts::Tracked => "--untracked-files=no",
        };
        let top = self.top(dir)?;
        let status = self.ok_raw(dir, &["status", "--porcelain=v1", "-z", untracked])?;
        let mut entries = status.split('\0').filter(|entry| !entry.is_empty());
        let mut files = Vec::new();
        while let Some(entry) = entries.next() {
            let (code, path) = entry.split_at(entry.len().min(3));
            if code.starts_with(['R', 'C']) || code[1..].starts_with(['R', 'C']) {
                entries.next();
            }
            files.push(top.join(path));
        }
        Ok(files)
    }

    fn log_messages(&self, dir: &Path, tag: Option<&str>) -> Result<Vec<String>, Error> {
        let range = match tag {
            Some(name) => format!("{}..HEAD", tag_ref(name)),
            None => "HEAD".to_string(),
        };
        let log = self.ok_raw(dir, &["log", "--first-parent", "--format=%B%x00", &range])?;
        Ok(log
            .split('\0')
            .map(str::trim)
            .filter(|message| !message.is_empty())
            .map(str::to_string)
            .collect())
    }
}

impl History for Git {
    fn changes(&self, dir: &Path, dirty: DirtyCounts) -> PortResult<Vec<PathBuf>> {
        self.changed_files(dir, dirty).map_err(port)
    }

    fn messages_since(&self, dir: &Path, tag: Option<&str>) -> PortResult<Vec<String>> {
        self.log_messages(dir, tag).map_err(port)
    }

    fn head(&self, dir: &Path) -> PortResult<String> {
        self.ok(dir, &["rev-parse", "HEAD"]).map_err(port)
    }

    fn tag_target(&self, dir: &Path, name: &str) -> PortResult<Option<String>> {
        self.target(dir, &tag_ref(name)).map_err(port)
    }

    fn branch_target(&self, dir: &Path, name: &str) -> PortResult<Option<String>> {
        self.target(dir, &branch_ref(name)).map_err(port)
    }

    fn is_valid_name(&self, dir: &Path, kind: RefKind, name: &str) -> PortResult<bool> {
        let full = match kind {
            RefKind::Tag => tag_ref(name),
            RefKind::Branch => branch_ref(name),
        };
        // git takes `refs/tags/-x` as a ref and refuses -x as a name.
        if name.starts_with('-') {
            return Ok(false);
        }
        Ok(self
            .probe(dir, &["check-ref-format", &full])
            .map_err(port)?
            .is_ok())
    }
}

impl Publisher for Git {
    fn commit(&self, dir: &Path, paths: &[PathBuf], message: &str) -> PortResult<String> {
        let paths: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
        let mut add = vec!["add", "--"];
        add.extend(paths.iter().map(String::as_str));
        self.ok(dir, &add).map_err(port)?;
        let mut commit = vec!["commit", "--quiet", "-m", message, "--"];
        commit.extend(paths.iter().map(String::as_str));
        self.ok(dir, &commit).map_err(port)?;
        self.ok(dir, &["rev-parse", "HEAD"]).map_err(port)
    }

    fn tag(&self, dir: &Path, name: &str, message: &str, force: bool) -> PortResult<()> {
        let mut args = vec!["tag", "-a", "-m", message];
        if force {
            args.push("-f");
        }
        args.extend(["--", name]);
        self.ok(dir, &args).map(drop).map_err(port)
    }

    fn branch(&self, dir: &Path, name: &str, force: bool) -> PortResult<()> {
        let mut args = vec!["branch"];
        if force {
            args.push("-f");
        }
        args.extend(["--", name]);
        self.ok(dir, &args).map(drop).map_err(port)
    }

    fn delete(&self, dir: &Path, tags: &[String], branches: &[String]) -> PortResult<()> {
        if !tags.is_empty() {
            let mut args = vec!["tag", "-d", "--"];
            args.extend(tags.iter().map(String::as_str));
            self.ok(dir, &args).map_err(port)?;
        }
        if !branches.is_empty() {
            let mut args = vec!["branch", "-D", "--"];
            args.extend(branches.iter().map(String::as_str));
            self.ok(dir, &args).map_err(port)?;
        }
        Ok(())
    }

    fn push(
        &self,
        dir: &Path,
        remote: &str,
        tags: &[String],
        branches: &[String],
        force: bool,
    ) -> PortResult<()> {
        let refspecs: Vec<String> = tags
            .iter()
            .map(|name| format!("{0}:{0}", tag_ref(name)))
            .chain(
                branches
                    .iter()
                    .map(|name| format!("{0}:{0}", branch_ref(name))),
            )
            .collect();
        let mut args = vec!["push", "--atomic"];
        if force {
            args.push("--force");
        }
        args.extend(["--", remote]);
        args.extend(refspecs.iter().map(String::as_str));
        self.ok(dir, &args).map(drop).map_err(port)
    }
}

#[cfg(test)]
#[path = "publish.test.rs"]
mod tests;
