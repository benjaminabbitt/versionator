//! One scenario's state: a scratch directory (the project), the last
//! command's output and exit code, and whether the last failure was an
//! assertion about what the binary did (as opposed to a setup that went
//! wrong).

use std::path::{Path, PathBuf};
use std::process::Command;

use cucumber::World;
use file_system::{Fs, Perms, Rooted};
use os::Mode;

use crate::command;
use crate::settings::settings;

/// Every variable versionator inspects to decide it is inside a CI provider.
/// The scenarios describe the plain-terminal behaviour (variables printed to
/// stdout), so a runner's own are cleared for every program a step starts.
const CI_PROVIDER_ENV: [&str; 8] = [
    "BASH_ENV",
    "CIRCLECI",
    "GITHUB_ACTIONS",
    "GITHUB_ENV",
    "GITHUB_OUTPUT",
    "GITLAB_CI",
    "JENKINS_URL",
    "TF_BUILD",
];

/// A git configuration file that is never created: pointing git's global
/// configuration at it keeps the developer's own out of every scenario.
const NO_GLOBAL_CONFIG: &str = ".no-global-gitconfig";

/// The program every `versionator` word in a command line stands for.
const PROGRAM: &str = "versionator";

#[derive(Debug, World)]
#[world(init = Self::new)]
pub struct VersionatorWorld {
    /// The project: a temporary directory, removed when the scenario ends.
    project: Rooted,
    /// The last command's stdout, or its stderr when stdout was empty.
    pub output: String,
    /// The last command's stderr, always (the warnings and failures it said).
    pub stderr: String,
    /// Variables set for every program a step starts (`the environment
    /// variable ... is ...`).
    pub env: Vec<(String, String)>,
    /// The bare repository `a bare remote` made, removed with the scenario.
    pub remote: Option<Rooted>,
    pub exit_code: i32,
    /// An assertion failed (the scenario's expectation, not its setup).
    pub assertion_failed: bool,
    /// What the failed assertion said.
    pub failure: Option<String>,
    /// What `I note ...` set aside for a later step to compare with.
    pub noted: Option<String>,
    /// The scenario is about the binary's own choice of format, so the
    /// harness's `--format` is not put in front of its commands.
    pub own_format: bool,
}

impl VersionatorWorld {
    fn new() -> VersionatorWorld {
        VersionatorWorld {
            project: Rooted::temp().expect("a temporary directory"),
            output: String::new(),
            stderr: String::new(),
            env: Vec::new(),
            remote: None,
            exit_code: 0,
            assertion_failed: false,
            failure: None,
            noted: None,
            own_format: false,
        }
    }

    /// The project's real directory.
    pub fn dir(&self) -> &Path {
        self.project.root()
    }

    fn real(&self, relative: &str) -> PathBuf {
        self.dir().join(relative)
    }

    /// `relative` as the file-system seam names it: under the project's root.
    fn seam(relative: &str) -> PathBuf {
        Path::new("/").join(relative)
    }

    // reprise:accept-drift: the docs generator and the acceptance harness each write a file through the file-system seam; they share no crate
    pub fn write(&self, relative: &str, content: &str) -> Result<(), String> {
        let path = Self::seam(relative);
        if let Some(parent) = path.parent() {
            self.project
                .create_dir_all(parent, Mode::DIR)
                .map_err(|e| format!("creating {}: {e}", parent.display()))?;
        }
        self.project
            .write_atomic(&path, content.as_bytes(), Perms::KeepOr(Mode::FILE))
            .map_err(|e| format!("writing {relative}: {e}"))
    }

    pub fn mkdir(&self, relative: &str) -> Result<(), String> {
        self.project
            .create_dir_all(&Self::seam(relative), Mode::DIR)
            .map_err(|e| format!("creating {relative}: {e}"))
    }

    pub fn read(&self, relative: &str) -> Result<String, String> {
        self.project
            .read_to_string(&Self::seam(relative))
            .map_err(|e| format!("reading {relative}: {e}"))
    }

    pub fn exists(&self, relative: &str) -> bool {
        self.project.exists(&Self::seam(relative)).unwrap_or(false)
    }

    /// `program args` in `directory` (relative to the project), CI provider
    /// variables cleared and git's own configuration kept out of it.
    fn command(&self, program: &Path, args: &[String], directory: &str) -> Command {
        let mut command = Command::new(program);
        command.args(args).current_dir(self.real(directory));
        for name in CI_PROVIDER_ENV {
            command.env_remove(name);
        }
        command.envs(self.env.iter().map(|(name, value)| (name, value)));
        command
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.real(NO_GLOBAL_CONFIG));
        command
    }

    /// Run `git args` in the project; its stdout, or why it failed.
    pub fn git(&self, args: &[&str]) -> Result<String, String> {
        let words: Vec<String> = args.iter().map(ToString::to_string).collect();
        let output = self
            .command(Path::new("git"), &words, "")
            .output()
            .map_err(|e| format!("git {args:?}: {e}"))?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            Err(format!(
                "git {args:?} failed: {}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ))
        }
    }

    /// A step's command line, run in `subdirectory` of the project. The
    /// program `versionator` is the binary under test; any other is run as
    /// named. A non-zero exit is the outcome, not an error.
    pub fn run(&mut self, line: &str, subdirectory: &str) -> Result<(), String> {
        let mut words = command::split(line)?;
        if words.is_empty() {
            return Err("empty command".to_string());
        }
        let program = words.remove(0);
        let (program, words) = if program == PROGRAM {
            (settings().binary.clone(), self.with_format(words))
        } else {
            (PathBuf::from(program), words)
        };
        let output = self
            .command(&program, &words, subdirectory)
            .output()
            .map_err(|e| format!("running {}: {e}", program.display()))?;
        self.stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        self.output = if stdout.is_empty() {
            String::from_utf8_lossy(&output.stderr).trim().to_string()
        } else {
            stdout
        };
        self.exit_code = output.status.code().unwrap_or(-1);
        Ok(())
    }

    fn with_format(&self, mut words: Vec<String>) -> Vec<String> {
        let names_format = words
            .iter()
            .any(|w| w == "--format" || w.starts_with("--format="));
        if let (Some(format), false, false) = (&settings().format, self.own_format, names_format) {
            words.splice(0..0, ["--format".to_string(), format.clone()]);
        }
        words
    }

    /// Mark the scenario's failure as an assertion's: the state a step looked
    /// at is not what the scenario says it should be (a tag that is not
    /// there, a file that was not written).
    pub fn fail(&mut self, message: String) -> String {
        self.assertion_failed = true;
        self.failure = Some(message.clone());
        message
    }

    /// Check an assertion, marking the scenario's failure as an assertion's.
    pub fn expect(&mut self, holds: bool, why: impl FnOnce() -> String) -> Result<(), String> {
        if holds {
            return Ok(());
        }
        let message = why();
        self.assertion_failed = true;
        self.failure = Some(message.clone());
        Err(message)
    }
}
