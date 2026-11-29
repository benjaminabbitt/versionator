//! Fake ports for the use cases: one world holding what each port
//! would give, and what was asked of it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use coded_diagnostic::Report;
use versionator_emit::{Facts, Provider};
use versionator_ports::*;
use versionator_stamp::{RepoState, UtcDateTime};

use crate::{App, Services};

pub const HASH: &str = "abc1234def5678901234567890123456789012ab";

pub struct World {
    pub root: Option<PathBuf>,
    pub version_path: Option<PathBuf>,
    pub version_text: String,
    pub settings: Settings,
    pub config_warnings: Vec<Report>,
    pub snapshot: Option<Snapshot>,
    pub env: Vec<(&'static str, &'static str)>,
    pub files: RefCell<BTreeMap<PathBuf, String>>,
    pub queried: RefCell<Vec<(String, DirtyCounts, Option<String>)>>,
    pub delivered: RefCell<Vec<(Provider, usize)>>,
    pub now: UtcDateTime,
}

pub fn snapshot(on_tag: bool, dirty: bool, commits_since: u64) -> Snapshot {
    Snapshot {
        state: RepoState {
            on_tag,
            dirty,
            commits_since,
            hash: HASH.to_string(),
            branch: Some("main".to_string()),
            datetime: UtcDateTime::new(2026, 11, 27, 14, 30, 0).unwrap(),
            latest_tag: Some("v1.2.3".to_string()),
            latest_version: Some(versionator_version::Version::parse("1.2.3").unwrap()),
        },
        facts: Facts {
            hash: HASH.to_string(),
            branch: "main".to_string(),
            commits_since_tag: Some(commits_since),
            uncommitted_changes: u64::from(dirty),
            version_source_hash: "5".repeat(40),
            commit_author: "Ada".to_string(),
            commit_author_email: "ada@example.com".to_string(),
            commit_date: Some(UtcDateTime::new(2026, 1, 2, 3, 4, 5).unwrap()),
            on_tag,
            tag_name: if on_tag {
                "v1.2.3".to_string()
            } else {
                String::new()
            },
        },
    }
}

impl Default for World {
    fn default() -> World {
        World::new()
    }
}

impl World {
    /// A project at the repository root `/repo`, VERSION `1.2.3`, HEAD on its tag.
    pub fn new() -> World {
        World {
            root: Some(PathBuf::from("/repo")),
            version_path: Some(PathBuf::from("/repo/VERSION")),
            version_text: "1.2.3\n".to_string(),
            settings: Settings {
                prefix: Some("v".to_string()),
                ..Settings::default()
            },
            config_warnings: Vec::new(),
            snapshot: Some(snapshot(true, false, 0)),
            env: Vec::new(),
            files: RefCell::new(BTreeMap::new()),
            queried: RefCell::new(Vec::new()),
            delivered: RefCell::new(Vec::new()),
            now: UtcDateTime::new(2026, 11, 27, 14, 30, 0).unwrap(),
        }
    }

    pub fn app<'a>(&'a self, cwd: &str) -> App<'a> {
        App::new(
            Services {
                clock: self,
                repository: self,
                environment: self,
                version_files: self,
                text_files: self,
                config: self,
                ci: self,
            },
            cwd,
        )
    }

    pub fn file(&self, path: &str, text: &str) {
        self.files
            .borrow_mut()
            .insert(PathBuf::from(path), text.to_string());
    }
}

impl Clock for World {
    fn now(&self) -> UtcDateTime {
        self.now
    }
}

impl Environment for World {
    fn var(&self, name: &str) -> Option<String> {
        self.env
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| (*v).to_string())
    }
}

impl Repository for World {
    fn root(&self, _dir: &Path) -> PortResult<Option<PathBuf>> {
        Ok(self.root.clone())
    }

    fn snapshot(
        &self,
        _dir: &Path,
        query: &Query<'_>,
        _now: UtcDateTime,
    ) -> PortResult<Option<Snapshot>> {
        self.queried.borrow_mut().push((
            query.scope.to_string(),
            query.dirty,
            query.prefix.map(str::to_string),
        ));
        Ok(self.snapshot.clone())
    }
}

impl VersionFiles for World {
    fn find(&self, _from: &Path, _stop_at: Option<&Path>) -> PortResult<Option<PathBuf>> {
        Ok(self.version_path.clone())
    }

    fn read(&self, _path: &Path) -> PortResult<String> {
        Ok(self.version_text.clone())
    }
}

impl TextFiles for World {
    fn read(&self, path: &Path) -> PortResult<String> {
        self.files.borrow().get(path).cloned().ok_or_else(|| {
            PortError::failed(Report::new("fake-missing").arg("path", path.display().to_string()))
        })
    }

    fn write(&self, path: &Path, text: &str) -> PortResult<()> {
        self.files
            .borrow_mut()
            .insert(path.to_path_buf(), text.to_string());
        Ok(())
    }
}

impl ConfigStore for World {
    fn load(&self, _dir: &Path) -> PortResult<Loaded> {
        Ok(Loaded {
            settings: self.settings.clone(),
            path: None,
            warnings: self.config_warnings.clone(),
        })
    }
}

impl CiOutput for World {
    fn deliver(&self, provider: Provider, vars: &BTreeMap<String, String>) -> PortResult<String> {
        self.delivered.borrow_mut().push((provider, vars.len()));
        Ok(provider.format(vars))
    }
}
