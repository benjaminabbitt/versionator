use coded_diagnostic::Diagnostic;
use versionator_ports::{DirtyCounts, Query, Repository, Snapshot};
use versionator_stamp::UtcDateTime;
use versionator_version::Version;

use super::tests_support::Repo;
use super::*;

fn now() -> UtcDateTime {
    UtcDateTime::new(2026, 11, 27, 14, 30, 0).unwrap()
}

fn read(
    repo: &Repo,
    declared: &str,
    scope: &str,
    dirty: DirtyCounts,
) -> Result<Option<Snapshot>, PortError> {
    let declared = Version::parse(declared).unwrap();
    let query = Query {
        declared: &declared,
        prefix: None,
        scope,
        dirty,
    };
    repo.git.snapshot(repo.dir(), &query, now())
}

fn snap(repo: &Repo, declared: &str) -> Snapshot {
    read(repo, declared, "", DirtyCounts::All).unwrap().unwrap()
}

#[test]
fn test_head_on_its_tag_is_on_tag_with_nothing_since() {
    let repo = Repo::new();
    repo.commit("one");
    repo.tag("v1.2.3");
    let snapshot = snap(&repo, "1.2.3");
    assert!(snapshot.state.on_tag);
    assert!(!snapshot.state.dirty);
    assert_eq!(snapshot.state.commits_since, 0);
    assert_eq!(snapshot.state.latest_tag.as_deref(), Some("v1.2.3"));
    assert_eq!(snapshot.state.branch.as_deref(), Some("main"));
    assert_eq!(snapshot.state.hash.len(), 40);
    assert_eq!(snapshot.state.hash, repo.run(&["rev-parse", "HEAD"]));
    assert_eq!(snapshot.state.datetime, now());
    assert_eq!(snapshot.facts.tag_name, "v1.2.3");
    assert_eq!(snapshot.facts.commits_since_tag, Some(0));
    assert_eq!(snapshot.facts.version_source_hash, snapshot.state.hash);
}

#[test]
fn test_an_annotated_tag_is_a_tag_too() {
    let repo = Repo::new();
    repo.commit("one");
    repo.annotated("v1.2.3");
    let snapshot = snap(&repo, "1.2.3");
    assert!(snapshot.state.on_tag);
    assert_eq!(snapshot.facts.version_source_hash, snapshot.state.hash);
}

#[test]
fn test_commits_after_the_tag_are_counted() {
    let repo = Repo::new();
    repo.commit("one");
    repo.tag("v1.2.3");
    repo.commit("two");
    repo.commit("three");
    let snapshot = snap(&repo, "1.2.3");
    assert!(!snapshot.state.on_tag);
    assert_eq!(snapshot.state.commits_since, 2);
    assert_eq!(snapshot.facts.commits_since_tag, Some(2));
    assert_ne!(snapshot.facts.version_source_hash, snapshot.state.hash);
}

#[test]
fn test_with_no_tag_the_commits_are_counted_from_the_root() {
    let repo = Repo::new();
    repo.commit("one");
    repo.commit("two");
    repo.commit("three");
    let snapshot = snap(&repo, "0.1.0");
    assert!(!snapshot.state.on_tag);
    assert_eq!(snapshot.state.commits_since, 3);
    assert_eq!(snapshot.state.latest_tag, None);
    assert_eq!(snapshot.state.latest_version, None);
    assert_eq!(snapshot.facts.commits_since_tag, None);
    assert_eq!(snapshot.facts.version_source_hash, "");
    assert_eq!(snapshot.facts.tag_name, "");
}

#[test]
fn test_the_highest_semver_is_the_base_not_the_newest_tag() {
    let repo = Repo::new();
    repo.commit("one");
    repo.tag("v1.10.0");
    repo.commit("two");
    repo.tag("v1.9.0");
    repo.commit("three");
    let snapshot = snap(&repo, "1.10.0");
    assert_eq!(snapshot.state.latest_tag.as_deref(), Some("v1.10.0"));
    assert_eq!(snapshot.state.commits_since, 2);
}

#[test]
fn test_tags_that_are_not_versions_of_the_project_are_not_counted_from() {
    let repo = Repo::new();
    repo.commit("one");
    repo.tag("v1.0.0");
    repo.commit("two");
    repo.tag("nightly");
    repo.tag("tools/v9.0.0");
    let snapshot = snap(&repo, "1.0.0");
    assert_eq!(snapshot.state.latest_tag.as_deref(), Some("v1.0.0"));
    assert_eq!(snapshot.state.commits_since, 1);
}

#[test]
fn test_a_scoped_project_reads_only_its_scoped_tags() {
    let repo = Repo::new();
    repo.commit("one");
    repo.tag("tools/v2.0.0");
    repo.commit("two");
    repo.tag("v5.0.0");
    let scoped = read(&repo, "2.0.0", "tools/", DirtyCounts::All)
        .unwrap()
        .unwrap();
    assert_eq!(scoped.state.latest_tag.as_deref(), Some("tools/v2.0.0"));
    assert_eq!(scoped.state.commits_since, 1);
    assert_eq!(scoped.facts.tag_name, "");
    let root = snap(&repo, "5.0.0");
    assert!(root.state.on_tag);
}

#[test]
fn test_a_prerelease_tag_is_on_tag_for_its_own_version_only() {
    let repo = Repo::new();
    repo.commit("one");
    repo.tag("v1.0.0");
    repo.commit("two");
    repo.tag("v1.1.0-rc.1");
    let own = snap(&repo, "1.1.0-rc.1");
    assert!(own.state.on_tag);
    let release = snap(&repo, "1.1.0");
    assert!(!release.state.on_tag);
    assert_eq!(
        release.state.latest_tag.as_deref(),
        Some("v1.0.0"),
        "a pre-release is not the released base"
    );
    assert_eq!(release.state.commits_since, 1);
}

#[test]
fn test_a_tag_not_reachable_from_head_is_not_a_base() {
    let repo = Repo::new();
    repo.commit("one");
    repo.run(&["checkout", "--quiet", "-b", "other"]);
    repo.commit("side");
    repo.tag("v9.0.0");
    repo.run(&["checkout", "--quiet", "main"]);
    repo.commit("two");
    let snapshot = snap(&repo, "0.1.0");
    assert_eq!(snapshot.state.latest_tag, None);
    assert_eq!(snapshot.state.latest_version, None);
    assert_eq!(snapshot.state.commits_since, 2);
}

#[test]
fn test_only_the_first_parent_line_is_counted_across_a_merge() {
    let repo = Repo::new();
    repo.commit("one");
    repo.tag("v1.0.0");
    repo.run(&["checkout", "--quiet", "-b", "feature"]);
    repo.commit("f1");
    repo.commit("f2");
    repo.run(&["checkout", "--quiet", "main"]);
    repo.commit("m1");
    repo.run(&["merge", "--quiet", "--no-ff", "-m", "merge", "feature"]);
    assert_eq!(snap(&repo, "1.0.0").state.commits_since, 2);
}

#[test]
fn test_an_untracked_file_is_dirty_only_when_all_changes_count() {
    let repo = Repo::new();
    repo.commit("one");
    repo.tag("v1.0.0");
    repo.write("new.txt", "new");
    let all = read(&repo, "1.0.0", "", DirtyCounts::All).unwrap().unwrap();
    assert!(all.state.dirty);
    assert_eq!(all.facts.uncommitted_changes, 1);
    let tracked = read(&repo, "1.0.0", "", DirtyCounts::Tracked)
        .unwrap()
        .unwrap();
    assert!(!tracked.state.dirty);
    assert_eq!(tracked.facts.uncommitted_changes, 0);
}

#[test]
fn test_a_modified_tracked_file_is_dirty_either_way() {
    let repo = Repo::new();
    repo.commit("one");
    repo.write("one", "changed");
    for dirty in [DirtyCounts::All, DirtyCounts::Tracked] {
        let snapshot = read(&repo, "1.0.0", "", dirty).unwrap().unwrap();
        assert!(snapshot.state.dirty, "{dirty:?}");
    }
}

#[test]
fn test_a_detached_head_has_no_branch() {
    let repo = Repo::new();
    repo.commit("one");
    repo.commit("two");
    repo.run(&["checkout", "--quiet", "--detach", "HEAD~1"]);
    let snapshot = snap(&repo, "0.1.0");
    assert_eq!(snapshot.state.branch, None);
    assert_eq!(snapshot.facts.branch, "");
}

#[test]
fn test_the_author_and_the_commit_date_are_head_s() {
    let repo = Repo::new();
    repo.commit("one");
    let facts = snap(&repo, "0.1.0").facts;
    assert_eq!(facts.commit_author, "Ada Lovelace");
    assert_eq!(facts.commit_author_email, "ada@example.com");
    assert_eq!(
        facts.commit_date,
        Some(UtcDateTime::new(2026, 1, 2, 3, 4, 5).unwrap())
    );
}

#[test]
fn test_outside_a_repository_there_is_no_snapshot_and_no_root() {
    let fs = file_system::Rooted::temp().unwrap();
    let git = super::tests_support::scratch_git(fs.root());
    assert_eq!(git.root(fs.root()).unwrap(), None);
    let declared = Version::parse("1.0.0").unwrap();
    let query = Query {
        declared: &declared,
        prefix: None,
        scope: "",
        dirty: DirtyCounts::All,
    };
    assert!(git.snapshot(fs.root(), &query, now()).unwrap().is_none());
}

#[test]
fn test_the_root_is_the_top_of_the_repository_from_a_subdirectory() {
    let repo = Repo::new();
    repo.commit("one");
    repo.write("sub/file", "x");
    let sub = repo.dir().join("sub");
    assert_eq!(repo.git.root(&sub).unwrap().unwrap(), repo.dir());
}

#[test]
fn test_a_repository_with_no_commit_is_declined() {
    let repo = Repo::new();
    let error = read(&repo, "0.1.0", "", DirtyCounts::All).unwrap_err();
    assert!(error.declined);
    assert_eq!(error.cause.code(), "versionator-git-no-commits");
}

#[test]
fn test_a_shallow_clone_off_a_tag_is_declined_with_the_fix() {
    let source = Repo::new();
    source.commit("one");
    source.tag("v1.0.0");
    source.commit("two");
    source.commit("three");
    let clone = Repo::new();
    let url = format!("file://{}", source.dir().display());
    clone.run(&["fetch", "--quiet", "--depth=1", &url, "main"]);
    clone.run(&["checkout", "--quiet", "FETCH_HEAD"]);
    let error = read(&clone, "1.0.0", "", DirtyCounts::All).unwrap_err();
    assert!(error.declined);
    assert_eq!(error.cause.code(), "versionator-git-shallow-clone");
}

#[test]
fn test_a_shallow_clone_on_its_tag_is_fine_because_nothing_is_counted() {
    let source = Repo::new();
    source.commit("one");
    source.commit("two");
    source.tag("v1.0.0");
    let clone = Repo::new();
    let url = format!("file://{}", source.dir().display());
    clone.run(&["fetch", "--quiet", "--depth=1", &url, "main", "--tags"]);
    clone.run(&["checkout", "--quiet", "FETCH_HEAD"]);
    let snapshot = snap(&clone, "1.0.0");
    assert!(snapshot.state.on_tag);
}

#[test]
fn test_git_not_being_there_is_a_failure_not_a_refusal() {
    let repo = Repo::new();
    let git = Git::new("no-such-git-program", vec![]);
    let declared = Version::parse("1.0.0").unwrap();
    let query = Query {
        declared: &declared,
        prefix: None,
        scope: "",
        dirty: DirtyCounts::All,
    };
    let error = git.snapshot(repo.dir(), &query, now()).unwrap_err();
    assert!(!error.declined);
}
