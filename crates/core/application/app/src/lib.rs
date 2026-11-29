//! The read-path commands as use cases: `output version`, `config vars`,
//! `output ci` and `output emit`, over the ports.
//!
//! Each command finds the VERSION file from the working directory up to the
//! repository root, reads it and the configuration beside it, asks the
//! repository where HEAD is, and makes the stamp; what is printed is the
//! stamp, the template rendered with it, or the variables. Nothing here
//! touches the file system, git, the clock or the environment: the
//! [`Services`] do.

mod ci;
mod emit;
mod error;
mod resolve;
mod show;
mod vars;

use std::path::{Path, PathBuf};

use versionator_ports::{
    CiOutput, Clock, ConfigStore, Environment, Repository, TextFiles, VersionFiles,
};

pub use ci::{CiRequest, CiShown};
pub use emit::{Dumped, EmitRequest, Emitted};
pub use error::{Class, Error, Warning, EN_US};
pub use show::{ShowRequest, Shown};
pub use vars::VarsShown;

/// What the application drives.
#[derive(Clone, Copy)]
pub struct Services<'a> {
    pub clock: &'a dyn Clock,
    pub repository: &'a dyn Repository,
    pub environment: &'a dyn Environment,
    pub version_files: &'a dyn VersionFiles,
    pub text_files: &'a dyn TextFiles,
    pub config: &'a dyn ConfigStore,
    pub ci: &'a dyn CiOutput,
}

/// The flags every command takes.
#[derive(Clone, Copy, Default, Debug)]
pub struct Options {
    /// `--ignore-untracked`: untracked files do not make the tree dirty,
    /// whatever `dirty.counts` says.
    pub ignore_untracked: bool,
}

/// The commands, run from a working directory.
pub struct App<'a> {
    services: Services<'a>,
    cwd: PathBuf,
}

impl<'a> App<'a> {
    pub fn new(services: Services<'a>, cwd: impl Into<PathBuf>) -> App<'a> {
        App {
            services,
            cwd: cwd.into(),
        }
    }

    /// `path` as the working directory sees it.
    fn in_cwd(&self, path: &Path) -> PathBuf {
        self.cwd.join(path)
    }
}

/// Fixed values for every port, for the tests of this crate and of the
/// command line over it.
#[cfg(any(test, feature = "test-support"))]
#[path = "fakes.rs"]
pub mod fakes;
