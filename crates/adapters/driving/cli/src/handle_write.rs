//! The commands that write: what they ask of the application and what they
//! say of what they did.

use std::io::Write;
use std::path::PathBuf;
use std::str::FromStr;

use cli_support::Failure;
use versionator_app::{
    BumpRequest, Bumped, Direction, InitRequest, ReleaseRequest, SetRequest, Why,
};
use versionator_commits::Mode;
use versionator_version::Level;

use crate::command::{
    CONFIG, DIRECTION, DRY_RUN, FORCE, LEVEL, MESSAGE, MODE, NO_BRANCH, REMOTE, VERSION_ARG,
};
use crate::handle::{app_failure, options, Run};
use crate::render::{BumpAnswer, InitAnswer, ReleaseAnswer, SetAnswer};

type Outcome = Result<(), Failure>;

fn level_of(word: &str) -> Level {
    match word {
        "major" => Level::Major,
        "minor" => Level::Minor,
        _ => Level::Patch,
    }
}

impl Run<'_, '_> {
    fn shown(&self, paths: &[PathBuf]) -> Vec<String> {
        paths.iter().map(|path| self.app.shown(path)).collect()
    }

    pub fn set(&self, out: &mut dyn Write, err: &mut dyn Write) -> Outcome {
        let request = SetRequest {
            version: self
                .matches
                .get_one::<String>(VERSION_ARG)
                .cloned()
                .unwrap_or_default(),
        };
        let done = self
            .app
            .set(options(self.matches), &request)
            .map_err(app_failure)?;
        self.notices(&done.warnings, err);
        let answer = SetAnswer {
            from: done.from.to_string(),
            to: done.to.to_string(),
            written: self.shown(&done.written),
        };
        self.answer(out, &answer, |out| {
            writeln!(out, "Set version {} -> {}", answer.from, answer.to)?;
            answer
                .written
                .iter()
                .try_for_each(|file| writeln!(out, "Wrote {file}"))
        })
    }

    pub fn bump(&self, out: &mut dyn Write, err: &mut dyn Write) -> Outcome {
        let step = self.matches.get_one::<String>(LEVEL).map(|level| {
            let direction = match self
                .matches
                .get_one::<String>(DIRECTION)
                .map(String::as_str)
            {
                Some("decrement") => Direction::Decrement,
                _ => Direction::Increment,
            };
            (level_of(level), direction)
        });
        // The parser admits only the three words.
        let mode = self
            .matches
            .get_one::<String>(MODE)
            .and_then(|word| Mode::from_str(word).ok())
            .unwrap_or(Mode::All);
        let request = BumpRequest {
            step,
            mode,
            dry_run: self.matches.get_flag(DRY_RUN),
        };
        let done = self
            .app
            .bump(options(self.matches), &request)
            .map_err(app_failure)?;
        self.notices(&done.warnings, err);
        let (answer, line) = match &done.bumped {
            Bumped::Moved {
                from,
                to,
                level,
                because,
                written,
                dry_run,
            } => {
                let lead = if *dry_run { "Would bump" } else { "Bumped" };
                (
                    BumpAnswer {
                        from: from.to_string(),
                        to: to.to_string(),
                        changed: true,
                        level: Some(level.to_string()),
                        because: because.clone(),
                        dry_run: *dry_run,
                        written: if *dry_run {
                            vec![]
                        } else {
                            self.shown(written)
                        },
                    },
                    format!("{lead} {from} -> {to} ({level})"),
                )
            }
            Bumped::Unchanged { version, why } => {
                let reason = match why {
                    Why::NoCommits => "no commit asks for a bump",
                    Why::Skipped => "a commit says to skip it",
                    Why::UpToDate => "the version is already where the commits take it",
                };
                (
                    BumpAnswer {
                        from: version.to_string(),
                        to: version.to_string(),
                        changed: false,
                        level: None,
                        because: None,
                        dry_run: request.dry_run,
                        written: vec![],
                    },
                    format!("No bump: {reason}; the version stays {version}"),
                )
            }
        };
        self.answer(out, &answer, |out| writeln!(out, "{line}"))
    }

    pub fn release(&self, out: &mut dyn Write, err: &mut dyn Write) -> Outcome {
        let push = self
            .matches
            .subcommand_name()
            .filter(|name| *name == "push");
        let remote = push.and_then(|_| {
            self.matches
                .subcommand_matches("push")
                .and_then(|m| m.get_one::<String>(REMOTE).cloned())
        });
        let request = ReleaseRequest {
            message: self.matches.get_one::<String>(MESSAGE).cloned(),
            no_branch: self.matches.get_flag(NO_BRANCH),
            force: self.matches.get_flag(FORCE),
            push: remote,
        };
        let done = self
            .app
            .release(options(self.matches), &request)
            .map_err(app_failure)?;
        self.notices(&done.warnings, err);
        let committed = self.shown(&done.committed);
        let answer = ReleaseAnswer {
            tag: done.tag.clone(),
            branch: done.branch.clone(),
            already: done.already,
            committed: committed.clone(),
            updated: done.updated,
            pushed_to: done.pushed_to.clone(),
        };
        self.answer(out, &answer, |out| {
            if done.updated > 0 {
                writeln!(out, "Updated {} file(s)", done.updated)?;
            }
            if committed == ["VERSION"] {
                writeln!(out, "Committed VERSION file")?;
            } else if !committed.is_empty() {
                writeln!(out, "Committed: {}", committed.join(", "))?;
            }
            if done.already {
                writeln!(out, "Tag {} is already at HEAD", done.tag)?;
            } else {
                writeln!(out, "Created tag {}", done.tag)?;
            }
            if let Some(branch) = &done.branch {
                writeln!(out, "Release branch {branch}")?;
            }
            match &done.pushed_to {
                Some(remote) => writeln!(out, "Pushed to {remote}"),
                None => Ok(()),
            }
        })
    }

    pub fn init(&self, out: &mut dyn Write) -> Outcome {
        let request = InitRequest {
            force: self.matches.get_flag(FORCE),
            version: self.matches.get_one::<String>(VERSION_ARG).cloned(),
            config: self.matches.get_flag(CONFIG),
        };
        let files = self.app.init(&request).map_err(app_failure)?;
        let answer = InitAnswer {
            written: self.shown(&files),
        };
        self.answer(out, &answer, |out| {
            answer
                .written
                .iter()
                .try_for_each(|file| writeln!(out, "Created {file}"))
        })
    }
}
