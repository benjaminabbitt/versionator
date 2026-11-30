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
    pub changes: Vec<PathBuf>,
    pub messages: Vec<String>,
    pub head: String,
    pub tags: RefCell<BTreeMap<String, String>>,
    pub branches: RefCell<BTreeMap<String, String>>,
    /// What was asked of the publisher, in order.
    pub calls: RefCell<Vec<String>>,
    pub push_fails: bool,
    /// The edits asked of the configuration, in order.
    pub config_edits: RefCell<Vec<ConfigEdit>>,
    /// The next write to the configuration finds an older generation.
    pub config_migrates: bool,
    /// A write to this path fails.
    pub write_fails: Option<PathBuf>,
}

pub fn snapshot(on_tag: bool, dirty: bool, commits_since: u64) -> Snapshot {
    Snapshot {
        // reprise:accept-drift: a test fixture: the fake world's snapshot and the stamp tests' state are different crates' fixtures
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
            changes: Vec::new(),
            messages: Vec::new(),
            head: HASH.to_string(),
            tags: RefCell::new(BTreeMap::new()),
            branches: RefCell::new(BTreeMap::new()),
            calls: RefCell::new(Vec::new()),
            push_fails: false,
            config_edits: RefCell::new(Vec::new()),
            config_migrates: false,
            write_fails: None,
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
                history: self,
                publisher: self,
                updates: self,
                config_edits: self,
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
    fn exists(&self, path: &Path) -> PortResult<bool> {
        Ok(self.files.borrow().contains_key(path))
    }

    fn read(&self, path: &Path) -> PortResult<String> {
        self.files.borrow().get(path).cloned().ok_or_else(|| {
            PortError::failed(Report::new("fake-missing").arg("path", path.display().to_string()))
        })
    }

    fn write(&self, path: &Path, text: &str) -> PortResult<()> {
        if self.write_fails.as_deref() == Some(path) {
            return Err(PortError::failed(Report::new("fake-write-failed")));
        }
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

impl History for World {
    fn changes(&self, _dir: &Path, _dirty: DirtyCounts) -> PortResult<Vec<PathBuf>> {
        Ok(self.changes.clone())
    }

    fn messages_since(&self, _dir: &Path, tag: Option<&str>) -> PortResult<Vec<String>> {
        self.calls
            .borrow_mut()
            .push(format!("messages-since {tag:?}"));
        Ok(self.messages.clone())
    }

    fn head(&self, _dir: &Path) -> PortResult<String> {
        Ok(self.head.clone())
    }

    fn tag_target(&self, _dir: &Path, name: &str) -> PortResult<Option<String>> {
        Ok(self.tags.borrow().get(name).cloned())
    }

    fn branch_target(&self, _dir: &Path, name: &str) -> PortResult<Option<String>> {
        Ok(self.branches.borrow().get(name).cloned())
    }

    fn is_valid_name(&self, _dir: &Path, _kind: RefKind, name: &str) -> PortResult<bool> {
        Ok(!name.contains(' '))
    }
}

impl Publisher for World {
    fn commit(&self, _dir: &Path, paths: &[PathBuf], message: &str) -> PortResult<String> {
        let names: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
        self.calls
            .borrow_mut()
            .push(format!("commit {} {message}", names.join(",")));
        Ok(self.head.clone())
    }

    // reprise:accept-drift: a test fake: recording a tag and a branch are two ports' methods
    fn tag(&self, _dir: &Path, name: &str, message: &str, force: bool) -> PortResult<()> {
        self.calls
            .borrow_mut()
            .push(format!("tag {name} {message} force={force}"));
        self.tags
            .borrow_mut()
            .insert(name.to_string(), self.head.clone());
        Ok(())
    }

    // reprise:accept-drift: a test fake: recording a tag and a branch are two ports' methods
    fn branch(&self, _dir: &Path, name: &str, force: bool) -> PortResult<()> {
        self.calls
            .borrow_mut()
            .push(format!("branch {name} force={force}"));
        self.branches
            .borrow_mut()
            .insert(name.to_string(), self.head.clone());
        Ok(())
    }

    fn delete(&self, _dir: &Path, tags: &[String], branches: &[String]) -> PortResult<()> {
        self.calls
            .borrow_mut()
            .push(format!("delete {tags:?} {branches:?}"));
        for tag in tags {
            self.tags.borrow_mut().remove(tag);
        }
        for branch in branches {
            self.branches.borrow_mut().remove(branch);
        }
        Ok(())
    }

    fn push(
        &self,
        _dir: &Path,
        remote: &str,
        tags: &[String],
        branches: &[String],
        force: bool,
    ) -> PortResult<()> {
        self.calls
            .borrow_mut()
            .push(format!("push {remote} {tags:?} {branches:?} force={force}"));
        if self.push_fails {
            return Err(PortError::failed(Report::new("fake-push-refused")));
        }
        Ok(())
    }
}

impl FileUpdates for World {
    /// Each update is the field's new value as the whole file: a file that
    /// is not there is the refusal the real port gives.
    fn plan(&self, requests: &[UpdateRequest]) -> PortResult<Vec<Rewrite>> {
        requests
            .iter()
            .map(|request| {
                let before = self
                    .files
                    .borrow()
                    .get(&request.file)
                    .cloned()
                    .ok_or_else(|| {
                        PortError::declined(
                            Report::new("fake-file-not-found")
                                .arg("file", request.file.display().to_string()),
                        )
                    })?;
                Ok(Rewrite {
                    file: request.file.clone(),
                    before,
                    after: format!("{}={}", request.path, request.value),
                })
            })
            .collect()
    }
}

impl ConfigEdits for World {
    fn edit(&self, dir: &Path, edits: &[ConfigEdit]) -> PortResult<ConfigWritten> {
        self.config_edits.borrow_mut().extend(edits.iter().cloned());
        Ok(ConfigWritten {
            path: dir.join(".versionator.yaml"),
            created: false,
            migrated: self.config_migrates,
        })
    }
}
