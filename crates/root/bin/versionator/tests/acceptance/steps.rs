//! The step definitions: the Go suite's (`tests/acceptance/acceptance_test.go`),
//! one for one, plus the few the new scenarios need. Each step is registered
//! for Given, When and Then alike, because a Gherkin `And` takes the keyword
//! before it and the Go suite used one definition for any keyword.
//!
//! A step's argument in double quotes is taken to the last quote on its line
//! and its `\"` read as `"`, so a scenario can name text that holds quotes
//! (the Go step patterns could not).

use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use regex::Regex;

use crate::versionfile;
use crate::world::VersionatorWorld;

type Outcome = Result<(), String>;

macro_rules! step {
    ($pattern:literal, fn $name:ident($($args:tt)*) $body:block) => {
        #[given(regex = $pattern)]
        #[when(regex = $pattern)]
        #[then(regex = $pattern)]
        fn $name($($args)*) -> Outcome $body
    };
}

/// The value of a lookup an assertion makes; its failure is the assertion's.
macro_rules! observed {
    ($world:expr, $lookup:expr) => {
        match $lookup {
            Ok(value) => value,
            Err(why) => return Err($world.fail(why)),
        }
    };
}

fn unescape(text: &str) -> String {
    text.replace("\\\"", "\"")
}

fn docstring(step: &Step) -> Result<&str, String> {
    step.docstring
        .as_deref()
        .ok_or_else(|| "the step has no doc string".to_string())
}

// --- Background ---

step!(
    r#"^a clean git repository$"#,
    fn a_clean_git_repository(world: &mut VersionatorWorld) {
        world.git(&["init"])?;
        world.git(&["config", "user.email", "test@example.com"])?;
        world.git(&["config", "user.name", "Test User"])?;
        Ok(())
    }
);

step!(
    r#"^versionator is installed$"#,
    fn versionator_is_installed(_world: &mut VersionatorWorld) {
        let binary = &crate::settings::settings().binary;
        if binary.as_os_str().is_empty() {
            return Err("versionator binary not found".to_string());
        }
        Ok(())
    }
);

/// A VERSION file, committed so the tree is clean for the commands that
/// refuse a dirty one.
fn committed_version(
    world: &mut VersionatorWorld,
    prefix: &str,
    version: &str,
    prerelease: &str,
    metadata: &str,
) -> Outcome {
    world.write(
        "VERSION",
        &versionfile::text(prefix, version, prerelease, metadata),
    )?;
    world.git(&["add", "VERSION"])?;
    world.git(&["commit", "-m", "Add VERSION"])?;
    Ok(())
}

step!(
    r#"^a VERSION file with version "([^"]*)"$"#,
    fn a_version_file_with_version(world: &mut VersionatorWorld, version: String) {
        committed_version(world, "", &version, "", "")
    }
);

step!(
    r#"^a VERSION file with prefix "([^"]*)" and version "([^"]*)"$"#,
    fn a_version_file_with_prefix_and_version(
        world: &mut VersionatorWorld,
        prefix: String,
        version: String,
    ) {
        committed_version(world, &prefix, &version, "", "")
    }
);

step!(
    r#"^a VERSION file with prefix "([^"]*)", version "([^"]*)" and prerelease "([^"]*)"$"#,
    fn a_version_file_with_prerelease(
        world: &mut VersionatorWorld,
        prefix: String,
        version: String,
        prerelease: String,
    ) {
        committed_version(world, &prefix, &version, &prerelease, "")
    }
);

step!(
    r#"^a VERSION file with prefix "([^"]*)", version "([^"]*)" and metadata "([^"]*)"$"#,
    fn a_version_file_with_metadata(
        world: &mut VersionatorWorld,
        prefix: String,
        version: String,
        metadata: String,
    ) {
        committed_version(world, &prefix, &version, "", &metadata)
    }
);

step!(
    r#"^a VERSION file with version "([^"]*)" and custom variable "([^"]*)" set to "([^"]*)"$"#,
    fn a_version_file_with_custom_variable(
        world: &mut VersionatorWorld,
        version: String,
        key: String,
        value: String,
    ) {
        world.write("VERSION", &versionfile::text("", &version, "", ""))?;
        world.write(
            ".versionator.yaml",
            &format!("custom:\n  {key}: \"{value}\"\n"),
        )?;
        world.git(&["add", "VERSION", ".versionator.yaml"])?;
        world.git(&["commit", "-m", "Add VERSION and config"])?;
        Ok(())
    }
);

step!(
    r#"^a committed file "([^"]*)" with content "([^"]*)"$"#,
    fn a_committed_file(world: &mut VersionatorWorld, path: String, content: String) {
        world.write(&path, &content)?;
        world.git(&["add", &path])?;
        world.git(&["commit", "-m", &format!("Add {path}")])?;
        Ok(())
    }
);

step!(
    r#"^a file "([^"]*)" with content "([^"]*)"$"#,
    fn a_file_with_content(world: &mut VersionatorWorld, path: String, content: String) {
        world.write(&path, &content)
    }
);

step!(
    r#"^an uncommitted file "([^"]*)" with content "([^"]*)"$"#,
    fn an_uncommitted_file(world: &mut VersionatorWorld, path: String, content: String) {
        world.write(&path, &content)
    }
);

step!(
    r#"^a template file "([^"]*)" with content "([^"]*)"$"#,
    fn a_template_file(world: &mut VersionatorWorld, path: String, content: String) {
        world.write(&path, &content)
    }
);

step!(
    r#"^a file "([^"]*)" with content:$"#,
    fn a_file_with_doc_string(world: &mut VersionatorWorld, path: String, step: &Step) {
        world.write(&path, docstring(step)?)
    }
);

step!(
    r#"^a config file with prerelease enabled and template "([^"]*)"$"#,
    fn a_config_with_prerelease_template(world: &mut VersionatorWorld, template: String) {
        world.write(
            ".versionator.yaml",
            &format!("prerelease:\n  enabled: true\n  template: \"{template}\"\n"),
        )
    }
);

step!(
    r#"^a config file with:$"#,
    fn a_config_file_with_doc_string(world: &mut VersionatorWorld, step: &Step) {
        world.write(".versionator.yaml", docstring(step)?)
    }
);

step!(
    r#"^a committed config file with:$"#,
    fn a_committed_config_file(world: &mut VersionatorWorld, step: &Step) {
        world.write(".versionator.yaml", docstring(step)?)?;
        world.git(&["add", ".versionator.yaml"])?;
        world.git(&["commit", "-m", "Add .versionator.yaml"])?;
        Ok(())
    }
);

step!(
    r#"^a subdirectory "([^"]*)"$"#,
    fn a_subdirectory(world: &mut VersionatorWorld, path: String) {
        world.mkdir(&path)
    }
);

step!(
    r#"^a VERSION file with version "([^"]*)" in subdirectory "([^"]*)"$"#,
    fn a_version_file_in_subdirectory(
        world: &mut VersionatorWorld,
        version: String,
        directory: String,
    ) {
        let path = format!("{directory}/VERSION");
        world.write(&path, &format!("{version}\n"))?;
        world.git(&["add", &path])?;
        world.git(&["commit", "-m", &format!("Add VERSION in {directory}")])?;
        Ok(())
    }
);

// --- Actions ---

step!(
    r#"^I run "([^"]*)"$"#,
    fn i_run(world: &mut VersionatorWorld, line: String) {
        world.run(&line, "")
    }
);

step!(
    r#"^I run "([^"]*)" in subdirectory "([^"]*)"$"#,
    fn i_run_in_subdirectory(world: &mut VersionatorWorld, line: String, directory: String) {
        world.run(&line, &directory)
    }
);

step!(
    r#"^I commit a file "([^"]*)" with content "([^"]*)"$"#,
    fn i_commit_a_file(world: &mut VersionatorWorld, path: String, content: String) {
        world.write(&path, &content)?;
        world.git(&["add", &path])?;
        world.git(&["commit", "-m", &format!("Update {path}")])?;
        Ok(())
    }
);

step!(
    r#"^I commit the VERSION changes$"#,
    fn i_commit_the_version_changes(world: &mut VersionatorWorld) {
        world.git(&["add", "VERSION"])?;
        // Nothing staged is fine: the VERSION file was already committed.
        if world.git(&["diff", "--cached", "--quiet"]).is_err() {
            world.git(&["commit", "-m", "Update VERSION"])?;
        }
        Ok(())
    }
);

step!(
    r#"^I create (\d+) commits with message prefix "([^"]*)"$"#,
    fn i_create_commits(world: &mut VersionatorWorld, count: usize, prefix: String) {
        for n in 1..=count {
            let file = format!("file_{n}.txt");
            world.write(&file, &format!("Content {n}"))?;
            world.git(&["add", &file])?;
            world.git(&["commit", "-m", &format!("{prefix} commit {n}")])?;
        }
        Ok(())
    }
);

step!(
    r#"^I create a commit with message "([^"]*)"$"#,
    fn i_create_a_commit(world: &mut VersionatorWorld, message: String) {
        let file = format!("commit_{}.txt", message.len());
        world.write(&file, &message)?;
        world.git(&["add", &file])?;
        world.git(&["commit", "-m", &message])?;
        Ok(())
    }
);

step!(
    r#"^I create a commit with message:$"#,
    fn i_create_a_commit_with_a_doc_string(world: &mut VersionatorWorld, step: &Step) {
        let message = docstring(step)?.to_string();
        let file = format!("commit_{}.txt", message.len());
        world.write(&file, &message)?;
        world.git(&["add", &file])?;
        world.git(&["commit", "-m", &message])?;
        Ok(())
    }
);

step!(
    r#"^I create a git tag "([^"]*)"$"#,
    fn i_create_a_git_tag(world: &mut VersionatorWorld, tag: String) {
        world.git(&["tag", &tag])?;
        Ok(())
    }
);

step!(
    r#"^a bare remote "([^"]*)"$"#,
    fn a_bare_remote(world: &mut VersionatorWorld, name: String) {
        let remote = file_system::Rooted::temp().map_err(|e| format!("a remote: {e}"))?;
        let path = remote.root().display().to_string();
        world.git(&["init", "--quiet", "--bare", "--initial-branch=main", &path])?;
        world.git(&["remote", "add", &name, &path])?;
        world.remote = Some(remote);
        Ok(())
    }
);

step!(
    r#"^the remote should have the tag "([^"]*)"$"#,
    fn the_remote_should_have_the_tag(world: &mut VersionatorWorld, tag: String) {
        let listed = remote_refs(world, &["tag", "-l"])?;
        let holds = listed.lines().any(|line| line == tag);
        world.expect(holds, || format!("remote tags {listed:?} lack {tag:?}"))
    }
);

step!(
    r#"^the remote should have the branch "([^"]*)"$"#,
    fn the_remote_should_have_the_branch(world: &mut VersionatorWorld, branch: String) {
        let listed = remote_refs(world, &["branch", "--format=%(refname:short)"])?;
        let holds = listed.lines().any(|line| line == branch);
        world.expect(holds, || {
            format!("remote branches {listed:?} lack {branch:?}")
        })
    }
);

step!(
    r#"^the remote should have no tags$"#,
    fn the_remote_should_have_no_tags(world: &mut VersionatorWorld) {
        let listed = remote_refs(world, &["tag", "-l"])?;
        world.expect(listed.trim().is_empty(), || {
            format!("remote tags: {listed:?}")
        })
    }
);

/// What `git <args>` says in the remote repository.
fn remote_refs(world: &VersionatorWorld, args: &[&str]) -> Result<String, String> {
    let remote = world.remote.as_ref().ok_or("no remote was made")?;
    let dir = remote.root().display().to_string();
    let mut words = vec!["--git-dir", dir.as_str()];
    words.extend_from_slice(args);
    world.git(&words)
}

step!(
    r#"^the history is cut to the last commit$"#,
    fn the_history_is_cut(world: &mut VersionatorWorld) {
        let head = world.git(&["rev-parse", "HEAD"])?;
        world.write(".git/shallow", &format!("{}\n", head.trim()))
    }
);

step!(
    r#"^HEAD is detached$"#,
    fn head_is_detached(world: &mut VersionatorWorld) {
        world.git(&["checkout", "--quiet", "--detach"])?;
        Ok(())
    }
);

step!(
    r#"^I create an annotated git tag "([^"]*)"$"#,
    fn i_create_an_annotated_git_tag(world: &mut VersionatorWorld, tag: String) {
        world.git(&["tag", "-a", &tag, "-m", &tag])?;
        Ok(())
    }
);

step!(
    r#"^I note the output$"#,
    fn i_note_the_output(world: &mut VersionatorWorld) {
        world.noted = Some(world.output.clone());
        Ok(())
    }
);

step!(
    r#"^I note the HEAD commit$"#,
    fn i_note_the_head_commit(world: &mut VersionatorWorld) {
        world.noted = Some(world.git(&["rev-parse", "HEAD"])?.trim().to_string());
        Ok(())
    }
);

// --- Assertions on the last command ---

step!(
    r#"^the output should be "(.*)"$"#,
    fn the_output_should_be(world: &mut VersionatorWorld, expected: String) {
        let expected = unescape(&expected);
        let holds = world.output == expected;
        let got = world.output.clone();
        world.expect(holds, || {
            format!("expected output {expected:?}, got {got:?}")
        })
    }
);

step!(
    r#"^the output should be the noted output$"#,
    fn the_output_should_be_the_noted_output(world: &mut VersionatorWorld) {
        let noted = world.noted.clone().ok_or("no output was noted")?;
        let holds = world.output == noted;
        let got = world.output.clone();
        world.expect(holds, || {
            format!("expected the noted output {noted:?}, got {got:?}")
        })
    }
);

step!(
    r#"^the output should contain "(.*)"$"#,
    fn the_output_should_contain(world: &mut VersionatorWorld, text: String) {
        output_contains(world, &unescape(&text))
    }
);

step!(
    r#"^the output should contain '([^']*)'$"#,
    fn the_output_should_contain_single(world: &mut VersionatorWorld, text: String) {
        output_contains(world, &text)
    }
);

fn output_contains(world: &mut VersionatorWorld, text: &str) -> Outcome {
    let holds = world.output.contains(text);
    let got = world.output.clone();
    world.expect(holds, || {
        format!("expected output to contain {text:?}, got {got:?}")
    })
}

step!(
    r#"^the output should not contain "(.*)"$"#,
    fn the_output_should_not_contain(world: &mut VersionatorWorld, text: String) {
        let text = unescape(&text);
        let holds = !world.output.contains(&text);
        let got = world.output.clone();
        world.expect(holds, || {
            format!("expected output not to contain {text:?}, got {got:?}")
        })
    }
);

step!(
    r#"^the error output should not contain "(.*)"$"#,
    fn the_error_output_should_not_contain(world: &mut VersionatorWorld, text: String) {
        let text = unescape(&text);
        let holds = !world.stderr.contains(&text);
        let got = world.stderr.clone();
        world.expect(holds, || {
            format!("expected error output not to contain {text:?}, got {got:?}")
        })
    }
);

step!(
    r#"^the error output should contain "(.*)"$"#,
    fn the_error_output_should_contain(world: &mut VersionatorWorld, text: String) {
        let text = unescape(&text);
        let holds = world.stderr.contains(&text);
        let got = world.stderr.clone();
        world.expect(holds, || {
            format!("expected the error output to contain {text:?}, got {got:?}")
        })
    }
);

step!(
    r#"^the error output should be empty$"#,
    fn the_error_output_should_be_empty(world: &mut VersionatorWorld) {
        let holds = world.stderr.is_empty();
        let got = world.stderr.clone();
        world.expect(holds, || format!("expected no error output, got {got:?}"))
    }
);

step!(
    r#"^the environment variable "([^"]*)" is "([^"]*)"$"#,
    fn the_environment_variable_is(world: &mut VersionatorWorld, name: String, value: String) {
        world.env.push((name, value));
        Ok(())
    }
);

step!(
    r#"^the output should match pattern "(.*)"$"#,
    fn the_output_should_match_pattern(world: &mut VersionatorWorld, pattern: String) {
        let pattern = unescape(&pattern);
        let regex = Regex::new(&pattern).map_err(|e| format!("invalid regex pattern: {e}"))?;
        let holds = regex.is_match(&world.output);
        let got = world.output.clone();
        world.expect(holds, || {
            format!("expected output to match pattern {pattern:?}, got {got:?}")
        })
    }
);

step!(
    r#"^the exit code should be (\d+)$"#,
    fn the_exit_code_should_be(world: &mut VersionatorWorld, expected: i32) {
        let holds = world.exit_code == expected;
        let (code, output) = (world.exit_code, world.output.clone());
        world.expect(holds, || {
            format!("expected exit code {expected}, got {code} (output: {output})")
        })
    }
);

step!(
    r#"^the exit code should be between (\d+) and (\d+)$"#,
    fn the_exit_code_should_be_between(world: &mut VersionatorWorld, low: i32, high: i32) {
        let holds = (low..=high).contains(&world.exit_code);
        let (code, output) = (world.exit_code, world.output.clone());
        world.expect(holds, || {
            format!("expected an exit code from {low} to {high}, got {code} (output: {output})")
        })
    }
);

step!(
    r#"^the binary chooses its own format$"#,
    fn the_binary_chooses_its_own_format(world: &mut VersionatorWorld) {
        world.own_format = true;
        Ok(())
    }
);

step!(
    r#"^the exit code should not be (\d+)$"#,
    fn the_exit_code_should_not_be(world: &mut VersionatorWorld, unexpected: i32) {
        let holds = world.exit_code != unexpected;
        world.expect(holds, || {
            format!("expected exit code not to be {unexpected}")
        })
    }
);

// --- Assertions on the repository ---

step!(
    r#"^a git tag "([^"]*)" should exist$"#,
    fn a_git_tag_should_exist(world: &mut VersionatorWorld, tag: String) {
        let listed = observed!(world, world.git(&["tag", "-l", "--", &tag]));
        let holds = listed.trim() == tag;
        world.expect(holds, || format!("tag {tag:?} does not exist"))
    }
);

step!(
    r#"^a git tag "([^"]*)" should not exist$"#,
    fn a_git_tag_should_not_exist(world: &mut VersionatorWorld, tag: String) {
        let listed = observed!(world, world.git(&["tag", "-l", "--", &tag]));
        let holds = listed.trim() != tag;
        world.expect(holds, || format!("tag {tag:?} exists but should not"))
    }
);

fn branch_exists(world: &VersionatorWorld, branch: &str) -> Result<bool, String> {
    let listed = world.git(&["branch", "--list", branch])?;
    let name = listed.trim().trim_start_matches("* ").trim();
    Ok(name == branch)
}

step!(
    r#"^a git branch "([^"]*)" should exist$"#,
    fn a_git_branch_should_exist(world: &mut VersionatorWorld, branch: String) {
        let holds = observed!(world, branch_exists(world, &branch));
        world.expect(holds, || format!("branch {branch:?} does not exist"))
    }
);

step!(
    r#"^a git branch "([^"]*)" should not exist$"#,
    fn a_git_branch_should_not_exist(world: &mut VersionatorWorld, branch: String) {
        let holds = !observed!(world, branch_exists(world, &branch));
        world.expect(holds, || format!("branch {branch:?} exists but should not"))
    }
);

step!(
    r#"^the tag "([^"]*)" should point to HEAD$"#,
    fn the_tag_should_point_to_head(world: &mut VersionatorWorld, tag: String) {
        let tagged = observed!(world, world.git(&["rev-parse", &format!("{tag}^{{}}")]));
        let head = observed!(world, world.git(&["rev-parse", "HEAD"]));
        let holds = tagged.trim() == head.trim();
        world.expect(holds, || format!("tag {tag:?} does not point to HEAD"))
    }
);

step!(
    r#"^the tag "([^"]*)" should have message "([^"]*)"$"#,
    fn the_tag_should_have_message(world: &mut VersionatorWorld, tag: String, message: String) {
        let listed = observed!(world, world.git(&["tag", "-l", "-n", &tag]));
        let holds = listed.contains(&message);
        world.expect(holds, || {
            format!("tag {tag:?} message does not contain {message:?}, got {listed:?}")
        })
    }
);

step!(
    r#"^the tag "([^"]*)" should be (\d+) commits ahead of "([^"]*)"$"#,
    fn the_tag_should_be_commits_ahead(
        world: &mut VersionatorWorld,
        tag: String,
        count: usize,
        base: String,
    ) {
        let counted = observed!(
            world,
            world.git(&["rev-list", "--count", &format!("{base}..{tag}")])
        );
        let actual: usize = counted
            .trim()
            .parse()
            .map_err(|e| format!("commit count: {e}"))?;
        world.expect(actual == count, || {
            format!("expected {count} commits between {base} and {tag}, got {actual}")
        })
    }
);

step!(
    r#"^the HEAD commit should be unchanged$"#,
    fn the_head_commit_should_be_unchanged(world: &mut VersionatorWorld) {
        let noted = world.noted.clone().ok_or("no HEAD commit was noted")?;
        let head = observed!(world, world.git(&["rev-parse", "HEAD"]))
            .trim()
            .to_string();
        world.expect(head == noted, || {
            format!("HEAD moved from {noted} to {head}")
        })
    }
);

// --- Assertions on the VERSION file and other files ---

fn version_part(
    world: &mut VersionatorWorld,
    name: &str,
    expected: &str,
    pick: fn(&versionfile::Parts) -> &str,
) -> Outcome {
    let text = observed!(world, world.read("VERSION"));
    let parts = versionfile::parts(&text);
    let actual = pick(&parts).to_string();
    world.expect(actual == expected, || {
        format!(
            "expected {name} {expected:?}, got {actual:?} (from VERSION: {:?})",
            text.trim()
        )
    })
}

step!(
    r#"^the VERSION should have version "([^"]*)"$"#,
    fn the_version_should_have_version(world: &mut VersionatorWorld, expected: String) {
        version_part(world, "version", &expected, |parts| &parts.core)
    }
);

step!(
    r#"^the VERSION should have prefix "([^"]*)"$"#,
    fn the_version_should_have_prefix(world: &mut VersionatorWorld, expected: String) {
        version_part(world, "prefix", &expected, |parts| &parts.prefix)
    }
);

step!(
    r#"^the VERSION should have prerelease "([^"]*)"$"#,
    fn the_version_should_have_prerelease(world: &mut VersionatorWorld, expected: String) {
        version_part(world, "prerelease", &expected, |parts| &parts.prerelease)
    }
);

step!(
    r#"^the VERSION should have metadata "([^"]*)"$"#,
    fn the_version_should_have_metadata(world: &mut VersionatorWorld, expected: String) {
        version_part(world, "metadata", &expected, |parts| &parts.metadata)
    }
);

step!(
    r#"^the file "([^"]*)" should exist$"#,
    fn the_file_should_exist(world: &mut VersionatorWorld, path: String) {
        let holds = world.exists(&path);
        world.expect(holds, || format!("file {path:?} does not exist"))
    }
);

step!(
    r#"^the file "([^"]*)" should not exist$"#,
    fn the_file_should_not_exist(world: &mut VersionatorWorld, path: String) {
        let holds = !world.exists(&path);
        world.expect(holds, || format!("file {path:?} exists"))
    }
);

step!(
    r#"^the file "([^"]*)" should contain "(.*)"$"#,
    fn the_file_should_contain(world: &mut VersionatorWorld, path: String, text: String) {
        file_contains(world, &path, &unescape(&text))
    }
);

step!(
    r#"^the file "([^"]*)" should contain '([^']*)'$"#,
    fn the_file_should_contain_single(world: &mut VersionatorWorld, path: String, text: String) {
        file_contains(world, &path, &text)
    }
);

fn file_contains(world: &mut VersionatorWorld, path: &str, text: &str) -> Outcome {
    let content = observed!(world, world.read(path));
    let holds = content.contains(text);
    world.expect(holds, || {
        format!("file {path:?} does not contain {text:?}, it holds {content:?}")
    })
}

step!(
    r#"^the file "([^"]*)" should not contain "(.*)"$"#,
    fn the_file_should_not_contain(world: &mut VersionatorWorld, path: String, text: String) {
        let text = unescape(&text);
        let content = observed!(world, world.read(&path));
        let holds = !content.contains(&text);
        world.expect(holds, || format!("file {path:?} contains {text:?}"))
    }
);
