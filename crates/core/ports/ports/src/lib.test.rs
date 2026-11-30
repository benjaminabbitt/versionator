//! The ports compose with the pure domain: a fake of each drives a stamp and a
//! CI provider's detection with nothing real behind them.

use versionator_emit::{Facts, Provider};
use versionator_stamp::{stamp, HashLengths, RepoState, Template, UtcDateTime};
use versionator_version::Version;

use super::*;

struct FixedClock(UtcDateTime);

impl Clock for FixedClock {
    fn now(&self) -> UtcDateTime {
        self.0
    }
}

struct FakeRepository {
    commits_since: u64,
}

impl Repository for FakeRepository {
    fn root(&self, _dir: &Path) -> PortResult<Option<PathBuf>> {
        Ok(Some(PathBuf::from("/repo")))
    }

    fn snapshot(
        &self,
        _dir: &Path,
        query: &Query<'_>,
        now: UtcDateTime,
    ) -> PortResult<Option<Snapshot>> {
        let hash = "abc1234def5678".to_string();
        Ok(Some(Snapshot {
            state: RepoState {
                on_tag: false,
                dirty: query.dirty == DirtyCounts::All,
                commits_since: self.commits_since,
                hash: hash.clone(),
                branch: Some("main".to_string()),
                datetime: now,
                latest_tag: Some("v1.2.3".to_string()),
                latest_version: Some(Version::parse("1.2.3").unwrap()),
            },
            facts: Facts {
                hash,
                branch: "main".to_string(),
                commits_since_tag: Some(self.commits_since),
                uncommitted_changes: 0,
                version_source_hash: String::new(),
                commit_author: String::new(),
                commit_author_email: String::new(),
                commit_date: None,
                on_tag: false,
                tag_name: String::new(),
            },
        }))
    }
}

struct FakeEnvironment(Vec<(&'static str, &'static str)>);

impl Environment for FakeEnvironment {
    fn var(&self, name: &str) -> Option<String> {
        self.0
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| (*v).to_string())
    }
}

#[test]
fn test_a_stamp_is_made_from_what_the_ports_give() {
    let clock = FixedClock(UtcDateTime::new(2026, 11, 27, 14, 30, 0).unwrap());
    let repository = FakeRepository { commits_since: 5 };
    let declared = Version::parse("1.2.3").unwrap();
    let query = Query {
        declared: &declared,
        prefix: Some("v"),
        scope: "",
        dirty: DirtyCounts::Tracked,
    };
    let snapshot = repository
        .snapshot(Path::new("/repo"), &query, clock.now())
        .unwrap()
        .unwrap();
    let stamped = stamp(
        &declared,
        Some("v"),
        Some(&snapshot.state),
        &Template::default(),
    )
    .unwrap();
    assert_eq!(stamped.text(), "v1.2.4-dev.5+gabc1234");
    assert_eq!(snapshot.state.short_hash(HashLengths::default()), "abc1234");
}

#[test]
fn test_the_ci_provider_is_detected_from_the_environment_the_port_gives() {
    let environment = FakeEnvironment(vec![("TF_BUILD", "True")]);
    assert_eq!(
        Provider::detect(|name| environment.var(name)),
        Some(Provider::Azure)
    );
}

#[test]
fn test_the_ports_are_usable_as_trait_objects() {
    let repository: Box<dyn Repository> = Box::new(FakeRepository { commits_since: 0 });
    let environment: Box<dyn Environment> = Box::new(FakeEnvironment(vec![]));
    let clock: Box<dyn Clock> =
        Box::new(FixedClock(UtcDateTime::new(2026, 1, 1, 0, 0, 0).unwrap()));
    assert_eq!(
        repository.root(Path::new("/x")).unwrap(),
        Some(PathBuf::from("/repo"))
    );
    assert_eq!(environment.var("X"), None);
    assert_eq!(clock.now().date(), "2026-01-01");
}

#[test]
fn test_a_port_failure_is_a_coded_report() {
    struct Failing;
    impl VersionFiles for Failing {
        fn find(&self, _from: &Path, _stop_at: Option<&Path>) -> PortResult<Option<PathBuf>> {
            Ok(None)
        }

        fn read(&self, path: &Path) -> PortResult<String> {
            Err(PortError::failed(
                Report::new("version-file-unreadable").arg("path", path.display().to_string()),
            ))
        }
    }
    assert_eq!(
        Failing
            .read(Path::new("/x/VERSION"))
            .unwrap_err()
            .cause
            .to_string(),
        "version-file-unreadable path=/x/VERSION"
    );
    assert!(!Failing.read(Path::new("/x")).unwrap_err().declined);
    assert!(PortError::declined(Report::new("x")).declined);
}

#[test]
fn test_a_config_edit_is_made_from_a_key_path() {
    assert_eq!(
        ConfigEdit::set(&["a", "b"], "v"),
        ConfigEdit::Set {
            path: vec!["a".to_string(), "b".to_string()],
            value: ConfigValue::Text("v".to_string())
        }
    );
    assert_eq!(
        ConfigEdit::remove(&["a"]),
        ConfigEdit::Remove {
            path: vec!["a".to_string()]
        }
    );
}

#[test]
fn test_the_built_in_release_templates_use_the_current_variable_names() {
    let release = Release::default();
    for template in [
        &release.tag_template,
        &release.branch_template,
        &release.message_template,
    ] {
        let names: Vec<&str> = template
            .split("{{")
            .skip(1)
            .filter_map(|rest| rest.split("}}").next())
            .collect();
        assert!(!names.is_empty(), "{template}");
        for name in names {
            assert!(
                name.chars()
                    .all(|c| c.is_ascii_lowercase() || c == '_' || c == '.'),
                "{name} in {template} is not a current name"
            );
        }
    }
}
