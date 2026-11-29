use std::path::PathBuf;

use versionator_ports::{DirtyCounts, History, Publisher, RefKind};

use crate::repository::tests_support::Repo;

fn repo_with_commit() -> Repo {
    let repo = Repo::new();
    repo.commit("one");
    repo
}

fn at(repo: &Repo, name: &str) -> PathBuf {
    repo.dir().join(name)
}

#[test]
fn test_changes_are_the_absolute_paths_of_modified_and_untracked_files() {
    let repo = repo_with_commit();
    repo.write("one", "changed");
    repo.write("new.txt", "n");
    let mut all = repo.git.changes(repo.dir(), DirtyCounts::All).unwrap();
    all.sort();
    assert_eq!(all, [at(&repo, "new.txt"), at(&repo, "one")]);
    let tracked = repo.git.changes(repo.dir(), DirtyCounts::Tracked).unwrap();
    assert_eq!(tracked, [at(&repo, "one")]);
}

#[test]
fn test_changes_from_a_subdirectory_are_still_rooted_at_the_repository() {
    let repo = repo_with_commit();
    repo.write("sub/file", "x");
    let sub = repo.dir().join("sub");
    let changes = repo.git.changes(&sub, DirtyCounts::All).unwrap();
    assert_eq!(changes, [at(&repo, "sub/file")]);
}

#[test]
fn test_a_renamed_file_is_one_change_at_its_new_name() {
    let repo = repo_with_commit();
    repo.run(&["mv", "one", "two"]);
    let changes = repo.git.changes(repo.dir(), DirtyCounts::All).unwrap();
    assert_eq!(changes, [at(&repo, "two")]);
}

#[test]
fn test_a_clean_tree_has_no_changes() {
    let repo = repo_with_commit();
    assert_eq!(
        repo.git.changes(repo.dir(), DirtyCounts::All).unwrap(),
        Vec::<PathBuf>::new()
    );
}

#[test]
fn test_messages_since_a_tag_are_the_commits_after_it_newest_first() {
    let repo = repo_with_commit();
    repo.tag("v1.0.0");
    repo.commit("two");
    repo.commit("three");
    assert_eq!(
        repo.git.messages_since(repo.dir(), Some("v1.0.0")).unwrap(),
        ["three", "two"]
    );
    assert_eq!(
        repo.git.messages_since(repo.dir(), None).unwrap(),
        ["three", "two", "one"]
    );
}

#[test]
fn test_a_multi_line_message_is_one_message() {
    let repo = repo_with_commit();
    repo.write("f", "f");
    repo.run(&["add", "f"]);
    repo.run(&["commit", "-q", "-m", "feat: x\n\nBREAKING CHANGE: y"]);
    let messages = repo.git.messages_since(repo.dir(), None).unwrap();
    assert_eq!(messages[0], "feat: x\n\nBREAKING CHANGE: y");
    assert_eq!(messages.len(), 2);
}

#[test]
fn test_head_and_the_targets_of_tags_and_branches() {
    let repo = repo_with_commit();
    repo.annotated("v1.0.0");
    let head = repo.git.head(repo.dir()).unwrap();
    assert_eq!(
        repo.git.tag_target(repo.dir(), "v1.0.0").unwrap(),
        Some(head.clone())
    );
    assert_eq!(repo.git.tag_target(repo.dir(), "v9").unwrap(), None);
    assert_eq!(
        repo.git.branch_target(repo.dir(), "main").unwrap(),
        Some(head)
    );
    assert_eq!(repo.git.branch_target(repo.dir(), "nope").unwrap(), None);
}

#[test]
fn test_names_git_refuses_are_not_valid_and_the_rest_are() {
    let repo = repo_with_commit();
    let valid = |kind, name| repo.git.is_valid_name(repo.dir(), kind, name).unwrap();
    assert!(valid(RefKind::Tag, "v1.0.0"));
    assert!(valid(RefKind::Tag, "tools/v1.0.0+build.5"));
    assert!(valid(RefKind::Branch, "release/v1.0.0"));
    assert!(!valid(RefKind::Tag, "release 1.0.0"));
    assert!(!valid(RefKind::Tag, "a..b"));
    assert!(!valid(RefKind::Branch, "x~1"));
    assert!(!valid(RefKind::Tag, "--delete"));
    assert!(!valid(RefKind::Branch, "-x"));
}

#[test]
fn test_commit_takes_only_the_paths_named_and_returns_the_new_head() {
    let repo = repo_with_commit();
    repo.write("a.txt", "a");
    repo.write("b.txt", "b");
    let hash = repo
        .git
        .commit(repo.dir(), &[at(&repo, "a.txt")], "add a")
        .unwrap();
    assert_eq!(hash, repo.git.head(repo.dir()).unwrap());
    assert_eq!(
        repo.git.changes(repo.dir(), DirtyCounts::All).unwrap(),
        [at(&repo, "b.txt")]
    );
    assert_eq!(repo.run(&["log", "-1", "--format=%s"]), "add a");
}

#[test]
fn test_commit_makes_a_new_commit_and_never_amends() {
    let repo = repo_with_commit();
    let before = repo.git.head(repo.dir()).unwrap();
    repo.write("a.txt", "a");
    repo.git
        .commit(repo.dir(), &[at(&repo, "a.txt")], "add a")
        .unwrap();
    assert_eq!(repo.run(&["rev-parse", "HEAD~1"]), before);
}

#[test]
fn test_a_tag_is_annotated_with_its_message_and_force_moves_it() {
    let repo = repo_with_commit();
    repo.git
        .tag(repo.dir(), "v1.0.0", "Release 1.0.0", false)
        .unwrap();
    assert_eq!(
        repo.run(&["tag", "-l", "--format=%(contents:subject)", "v1.0.0"]),
        "Release 1.0.0"
    );
    repo.commit("two");
    assert!(repo.git.tag(repo.dir(), "v1.0.0", "again", false).is_err());
    repo.git.tag(repo.dir(), "v1.0.0", "again", true).unwrap();
    assert_eq!(
        repo.git.tag_target(repo.dir(), "v1.0.0").unwrap(),
        Some(repo.git.head(repo.dir()).unwrap())
    );
}

#[test]
fn test_a_branch_is_made_at_head_and_force_moves_it() {
    let repo = repo_with_commit();
    repo.git.branch(repo.dir(), "release/v1", false).unwrap();
    repo.commit("two");
    assert!(repo.git.branch(repo.dir(), "release/v1", false).is_err());
    repo.git.branch(repo.dir(), "release/v1", true).unwrap();
    assert_eq!(
        repo.git.branch_target(repo.dir(), "release/v1").unwrap(),
        Some(repo.git.head(repo.dir()).unwrap())
    );
}

#[test]
fn test_a_name_that_looks_like_an_option_is_a_name_not_an_option() {
    let repo = repo_with_commit();
    let error = repo.git.tag(repo.dir(), "--delete", "m", false);
    // git refuses the name; it never reads it as --delete.
    assert!(error.is_err());
    assert_eq!(repo.run(&["tag", "-l"]), "");
}

#[test]
fn test_delete_removes_the_tags_and_branches_named() {
    let repo = repo_with_commit();
    repo.git.tag(repo.dir(), "v1", "m", false).unwrap();
    repo.git.branch(repo.dir(), "b1", false).unwrap();
    repo.git
        .delete(repo.dir(), &["v1".to_string()], &["b1".to_string()])
        .unwrap();
    assert_eq!(repo.run(&["tag", "-l"]), "");
    assert_eq!(repo.git.branch_target(repo.dir(), "b1").unwrap(), None);
}

fn with_remote(repo: &Repo) -> Repo {
    let remote = Repo::new();
    remote.run(&["config", "receive.denyCurrentBranch", "ignore"]);
    let bare = Repo::new();
    bare.run(&["init", "--quiet", "--bare", "--initial-branch=main"]);
    repo.run(&["remote", "add", "origin", &bare.dir().display().to_string()]);
    drop(remote);
    bare
}

#[test]
fn test_push_sends_the_tag_and_the_branch_to_the_remote_together() {
    let repo = repo_with_commit();
    let bare = with_remote(&repo);
    repo.git.tag(repo.dir(), "v1.0.0", "m", false).unwrap();
    repo.git
        .branch(repo.dir(), "release/v1.0.0", false)
        .unwrap();
    repo.git
        .push(
            repo.dir(),
            "origin",
            &["v1.0.0".to_string()],
            &["release/v1.0.0".to_string()],
            false,
        )
        .unwrap();
    assert_eq!(bare.run(&["tag", "-l"]), "v1.0.0");
    assert_eq!(
        bare.run(&["branch", "--list", "release/*", "--format=%(refname:short)"]),
        "release/v1.0.0"
    );
}

#[test]
fn test_a_push_is_atomic_when_one_ref_is_refused_none_arrives() {
    let repo = repo_with_commit();
    let bare = with_remote(&repo);
    repo.git.branch(repo.dir(), "release/v1", false).unwrap();
    repo.git
        .push(
            repo.dir(),
            "origin",
            &[],
            &["release/v1".to_string()],
            false,
        )
        .unwrap();
    // The remote's branch is now behind a different history: a second push of
    // a diverged branch together with a new tag is refused whole.
    repo.commit("two");
    repo.git.branch(repo.dir(), "release/v1", true).unwrap();
    repo.git.tag(repo.dir(), "v2", "m", false).unwrap();
    let pushed = repo.git.push(
        repo.dir(),
        "origin",
        &["v2".to_string()],
        &["release/v1".to_string()],
        false,
    );
    assert!(pushed.is_ok(), "a fast-forward is not refused");
    // Rewrite history so the branch diverges.
    repo.run(&["checkout", "--quiet", "--orphan", "other"]);
    repo.run(&["commit", "--quiet", "--allow-empty", "-m", "unrelated"]);
    repo.run(&["branch", "-f", "release/v1", "HEAD"]);
    repo.git.tag(repo.dir(), "v3", "m", false).unwrap();
    let refused = repo.git.push(
        repo.dir(),
        "origin",
        &["v3".to_string()],
        &["release/v1".to_string()],
        false,
    );
    assert!(refused.is_err());
    assert!(
        !bare.run(&["tag", "-l"]).contains("v3"),
        "atomic: the tag stays home"
    );
    repo.git
        .push(
            repo.dir(),
            "origin",
            &["v3".to_string()],
            &["release/v1".to_string()],
            true,
        )
        .unwrap();
    assert!(bare.run(&["tag", "-l"]).contains("v3"));
}

#[test]
fn test_a_remote_that_looks_like_an_option_is_a_name_not_an_option() {
    let repo = repo_with_commit();
    repo.git.tag(repo.dir(), "v1", "m", false).unwrap();
    assert!(repo
        .git
        .push(repo.dir(), "--mirror", &["v1".to_string()], &[], false)
        .is_err());
}
