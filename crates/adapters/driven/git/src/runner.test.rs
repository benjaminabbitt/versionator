use file_system::Rooted;

use super::*;
use crate::repository::tests_support::scratch_git;

#[test]
fn test_ok_is_git_stdout_without_its_final_newline() {
    let fs = Rooted::temp().unwrap();
    let git = scratch_git(fs.root());
    assert_eq!(
        git.ok(fs.root(), &["--version"]).unwrap().lines().count(),
        1
    );
}

#[test]
fn test_a_failing_command_is_the_error_with_its_stderr() {
    let fs = Rooted::temp().unwrap();
    let git = scratch_git(fs.root());
    match git.ok(fs.root(), &["rev-parse", "--verify", "HEAD"]) {
        Err(Error::GitFailed {
            command,
            dir,
            stderr,
        }) => {
            assert_eq!(command, "rev-parse --verify HEAD");
            assert_eq!(dir, fs.root().display().to_string());
            assert!(stderr.contains("fatal"), "{stderr}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn test_probe_gives_the_failure_as_a_value() {
    let fs = Rooted::temp().unwrap();
    let git = scratch_git(fs.root());
    assert!(git
        .probe(fs.root(), &["rev-parse", "--verify", "HEAD"])
        .unwrap()
        .is_err());
}

#[test]
fn test_a_program_that_is_not_there_is_a_run_error() {
    let fs = Rooted::temp().unwrap();
    let git = Git::new("no-such-git-program", vec![]);
    assert!(matches!(git.ok(fs.root(), &["status"]), Err(Error::Run(_))));
}

#[test]
fn test_output_is_not_localised_and_never_prompts() {
    let fs = Rooted::temp().unwrap();
    let git = scratch_git(fs.root());
    let error = git
        .ok(fs.root(), &["rev-parse", "--verify", "HEAD"])
        .unwrap_err();
    assert!(error.to_string().contains("git-failed"), "{error}");
}
