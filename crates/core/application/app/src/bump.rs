//! `bump`: the next version, from a level asked for or from the commits.

use std::path::PathBuf;

use coded_diagnostic::Report;
use versionator_commits::{analyze, Analysis, Context, Mode, Outcome};
use versionator_version::{Level, Version};

use crate::write::{files_of, version_text};
use crate::{App, Error, Options};

/// Which way a level moves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Increment,
    Decrement,
}

#[derive(Clone, Copy, Debug)]
pub struct BumpRequest {
    /// A level and a direction asked for; none reads the commits.
    pub step: Option<(Level, Direction)>,
    /// What marks a commit as a bump, when reading the commits.
    pub mode: Mode,
    /// Say what would change and change nothing.
    pub dry_run: bool,
}

/// What a bump came to.
#[derive(Debug)]
pub enum Bumped {
    /// VERSION moves to `to`.
    Moved {
        from: Version,
        to: Version,
        level: Level,
        /// The message of the commit that asked for it, when the commits did.
        because: Option<String>,
        written: Vec<PathBuf>,
        dry_run: bool,
    },
    /// The commits ask for nothing past what VERSION is.
    Unchanged { version: Version, why: Why },
}

/// Why a bump left the version alone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// No commit asks for a bump.
    NoCommits,
    /// A commit says to skip it.
    Skipped,
    /// VERSION is already where the commits take it, or past.
    UpToDate,
}

#[derive(Debug)]
pub struct BumpDone {
    pub bumped: Bumped,
    pub warnings: Vec<Report>,
}

impl App<'_> {
    pub fn bump(&self, options: Options, request: &BumpRequest) -> Result<BumpDone, Error> {
        let resolved = self.resolve(options)?;
        let (to, level, because) = match request.step {
            Some((level, direction)) => {
                let to = match direction {
                    Direction::Increment => resolved.declared.increment(level),
                    Direction::Decrement => {
                        resolved.declared.decrement(level).map_err(Error::Version)?
                    }
                };
                (to, level, None)
            }
            None => match self.read_commits(&resolved, request.mode)? {
                Auto::Moves { to, level, because } => (to, level, Some(because)),
                Auto::Stays(why) => {
                    return Ok(BumpDone {
                        bumped: Bumped::Unchanged {
                            version: resolved.declared,
                            why,
                        },
                        warnings: resolved.warnings,
                    })
                }
            },
        };
        let planned = self.plan_updates(&resolved, &to)?;
        if !request.dry_run {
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
        Ok(BumpDone {
            bumped: Bumped::Moved {
                from: resolved.declared,
                to,
                level,
                because,
                written,
                dry_run: request.dry_run,
            },
            warnings,
        })
    }
}

enum Auto {
    Moves {
        to: Version,
        level: Level,
        because: String,
    },
    Stays(Why),
}

impl App<'_> {
    /// The bump the commits since the latest tag ask for, counted from that
    /// tag: the same commits give the same version however often it runs.
    fn read_commits(&self, resolved: &crate::resolve::Resolved, mode: Mode) -> Result<Auto, Error> {
        let latest = resolved.snapshot.as_ref().and_then(|snapshot| {
            snapshot
                .state
                .latest_tag
                .clone()
                .zip(snapshot.state.latest_version.clone())
        });
        let (tag, base) = match latest {
            Some((tag, version)) => (Some(tag), version),
            None => (None, resolved.declared.clone()),
        };
        let messages = self
            .services
            .history
            .messages_since(resolved.dir(), tag.as_deref())?;
        let analysis: Analysis = analyze(
            &messages,
            mode,
            Context {
                major: base.major(),
                pre_1_0: resolved.settings.pre_1_0,
            },
        );
        let (level, commit) = match analysis.outcome() {
            Outcome::Nothing => return Ok(Auto::Stays(Why::NoCommits)),
            Outcome::Skip { .. } => return Ok(Auto::Stays(Why::Skipped)),
            Outcome::Bump { level, commit } => (level, commit),
        };
        let target = base
            .without_metadata()
            .increment(level)
            .with_metadata(&resolved.declared.metadata_string())
            .map_err(Error::Version)?;
        if target.precedence_cmp(&resolved.declared) != std::cmp::Ordering::Greater {
            return Ok(Auto::Stays(Why::UpToDate));
        }
        Ok(Auto::Moves {
            to: target,
            level,
            because: first_line(&messages[commit]),
        })
    }
}

fn first_line(message: &str) -> String {
    message.lines().next().unwrap_or_default().to_string()
}

#[cfg(test)]
#[path = "bump.test.rs"]
mod tests;
