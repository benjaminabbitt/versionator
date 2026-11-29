//! The ports compose with the pure domain: a fake of each drives a stamp, a
//! bump and a CI provider's detection with nothing real behind them.

use versionator_commits::{analyze, Context, Kind, Mode, Pre1_0};
use versionator_emit::{Facts, Provider};
use versionator_stamp::{stamp, RepoState, Template, UtcDateTime};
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
    messages: Vec<String>,
}

impl Repository for FakeRepository {
    fn state(&self, datetime: UtcDateTime) -> PortResult<Option<RepoState>> {
        Ok(Some(RepoState {
            on_tag: false,
            dirty: false,
            commits_since: self.commits_since,
            hash: "abc1234def5678".to_string(),
            branch: Some("main".to_string()),
            datetime,
            latest_tag: Some("v1.2.3".to_string()),
        }))
    }

    fn facts(&self) -> PortResult<Option<Facts>> {
        Ok(None)
    }

    fn commit_messages_since_tag(&self) -> PortResult<Vec<String>> {
        Ok(self.messages.clone())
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
    let repository = FakeRepository {
        commits_since: 5,
        messages: vec![],
    };
    let state = repository.state(clock.now()).unwrap();
    let declared = Version::parse("1.2.3").unwrap();
    let stamped = stamp(&declared, Some("v"), state.as_ref(), &Template::default()).unwrap();
    assert_eq!(stamped.text(), "v1.2.4-dev.5.gabc1234");
}

#[test]
fn test_a_bump_is_decided_from_the_messages_the_repository_gives() {
    let repository = FakeRepository {
        commits_since: 2,
        messages: vec!["fix: a".to_string(), "feat: b".to_string()],
    };
    let messages = repository.commit_messages_since_tag().unwrap();
    let analysis = analyze(
        &messages,
        Mode::All,
        Context {
            major: 1,
            pre_1_0: Pre1_0::Unstable,
        },
    );
    assert_eq!(analysis.bump, Kind::Minor);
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
    let repository: Box<dyn Repository> = Box::new(FakeRepository {
        commits_since: 0,
        messages: vec![],
    });
    let environment: Box<dyn Environment> = Box::new(FakeEnvironment(vec![]));
    let clock: Box<dyn Clock> =
        Box::new(FixedClock(UtcDateTime::new(2026, 1, 1, 0, 0, 0).unwrap()));
    assert!(repository.facts().unwrap().is_none());
    assert_eq!(environment.var("X"), None);
    assert_eq!(clock.now().date(), "2026-01-01");
}

#[test]
fn test_a_port_failure_is_a_coded_report() {
    struct Failing;
    impl Environment for Failing {
        fn var(&self, _name: &str) -> Option<String> {
            None
        }
    }
    fn open(_environment: &dyn Environment) -> PortResult<()> {
        Err(Report::new("git-cli-not-a-repository").arg("path", "/x"))
    }
    assert_eq!(
        open(&Failing).unwrap_err().to_string(),
        "git-cli-not-a-repository path=/x"
    );
}
