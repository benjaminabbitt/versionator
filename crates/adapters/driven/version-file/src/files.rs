use std::io;
use std::path::{Path, PathBuf};

use coded_diagnostic::Report;
use file_system::{Fs, Perms};
use os::Mode;
use versionator_ports::{PortError, PortResult, TextFiles, VersionFiles};

use crate::Error;

/// The name of a project's version file.
pub const VERSION_FILE: &str = "VERSION";

fn failed(error: Error) -> PortError {
    PortError::failed(Report::of(&error))
}

/// A failure to read `path`, from what the file system said.
fn read_failed(path: &Path, cause: &std::io::Error) -> PortError {
    failed(Error::Read {
        path: path.display().to_string(),
        cause: cause.to_string(),
    })
}

fn read_text(fs: &dyn Fs, path: &Path) -> PortResult<String> {
    fs.read_to_string(path)
        .map_err(|cause| read_failed(path, &cause))
}

/// The VERSION file: found from a directory upward, read, never created.
#[derive(Debug)]
pub struct VersionFile<'a> {
    fs: &'a dyn Fs,
}

impl<'a> VersionFile<'a> {
    pub fn new(fs: &'a dyn Fs) -> VersionFile<'a> {
        VersionFile { fs }
    }
}

impl VersionFiles for VersionFile<'_> {
    fn find(&self, from: &Path, stop_at: Option<&Path>) -> PortResult<Option<PathBuf>> {
        // The directory `stop_at` names is looked in; what is above it is not.
        let above = |dir: &Path| stop_at.is_some_and(|root| root != dir && root.starts_with(dir));
        Ok(project_dir::nearest_ancestor(from, above, |dir| {
            project_dir::holds_entry(self.fs, dir, VERSION_FILE)
        })
        .map(|dir| dir.join(VERSION_FILE)))
    }

    fn read(&self, path: &Path) -> PortResult<String> {
        read_text(self.fs, path)
    }
}

/// Text files named by the user: a template to read, an output to write.
#[derive(Debug)]
pub struct TextFile<'a> {
    fs: &'a dyn Fs,
}

impl<'a> TextFile<'a> {
    pub fn new(fs: &'a dyn Fs) -> TextFile<'a> {
        TextFile { fs }
    }

    fn write_text(&self, path: &Path, text: &str) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            self.fs.create_dir_all(parent, Mode::DIR)?;
        }
        self.fs
            .write_atomic(path, text.as_bytes(), Perms::KeepOr(Mode::FILE))
    }
}

impl TextFiles for TextFile<'_> {
    fn exists(&self, path: &Path) -> PortResult<bool> {
        self.fs
            .exists(path)
            .map_err(|cause| read_failed(path, &cause))
    }

    fn read(&self, path: &Path) -> PortResult<String> {
        read_text(self.fs, path)
    }

    fn write(&self, path: &Path, text: &str) -> PortResult<()> {
        self.write_text(path, text).map_err(|cause| {
            failed(Error::Write {
                path: path.display().to_string(),
                cause: cause.to_string(),
            })
        })
    }
}

#[cfg(test)]
#[path = "files.test.rs"]
mod tests;
