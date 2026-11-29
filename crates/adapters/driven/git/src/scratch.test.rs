//! Real git in a scratch directory.

use std::ffi::OsString;
use std::path::Path;

use file_system::{Fs, Perms, Rooted};
use os::Mode;

use crate::Git;

/// A git that sees only a scratch home, a fixed identity and a fixed commit
/// time, so what it says does not depend on the machine it runs on.
pub(crate) fn scratch_git(home: &Path) -> Git {
    let pairs = [
        ("PATH", "/usr/local/bin:/usr/bin:/bin"),
        ("HOME", home.to_str().unwrap()),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_AUTHOR_NAME", "Ada Lovelace"),
        ("GIT_AUTHOR_EMAIL", "ada@example.com"),
        ("GIT_COMMITTER_NAME", "Ada Lovelace"),
        ("GIT_COMMITTER_EMAIL", "ada@example.com"),
        ("GIT_AUTHOR_DATE", "2026-01-02T03:04:05Z"),
        ("GIT_COMMITTER_DATE", "2026-01-02T03:04:05Z"),
    ];
    Git::new(
        "git",
        pairs
            .iter()
            .map(|(k, v)| (OsString::from(k), OsString::from(v)))
            .collect(),
    )
}

pub(crate) struct Repo {
    pub fs: Rooted,
    pub git: Git,
}

impl Repo {
    /// An initialised repository on `main`, with no commit.
    pub fn new() -> Repo {
        let fs = Rooted::temp().unwrap();
        let git = scratch_git(fs.root());
        let repo = Repo { fs, git };
        repo.run(&["init", "--quiet", "--initial-branch=main"]);
        repo.run(&["config", "commit.gpgsign", "false"]);
        repo.run(&["config", "tag.gpgsign", "false"]);
        repo
    }

    pub fn dir(&self) -> &Path {
        self.fs.root()
    }

    pub fn run(&self, args: &[&str]) -> String {
        self.git.ok(self.dir(), args).unwrap()
    }

    pub fn write(&self, relative: &str, text: &str) {
        let path = Path::new("/").join(relative);
        if let Some(parent) = path.parent() {
            self.fs.create_dir_all(parent, Mode::DIR).unwrap();
        }
        self.fs
            .write_atomic(&path, text.as_bytes(), Perms::KeepOr(Mode::FILE))
            .unwrap();
    }

    /// A commit with a file of its own.
    pub fn commit(&self, name: &str) {
        self.write(name, name);
        self.run(&["add", "--", name]);
        self.run(&["commit", "--quiet", "-m", name]);
    }

    pub fn tag(&self, name: &str) {
        self.run(&["tag", "--", name]);
    }

    pub fn annotated(&self, name: &str) {
        self.run(&["tag", "-a", "-m", name, "--", name]);
    }
}
