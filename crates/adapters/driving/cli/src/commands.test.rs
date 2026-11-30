use versionator_app::fakes::{snapshot, World};

use crate::tests::{versionator_in, Answer};

fn on_tag() -> World {
    World::new()
}

fn past_tag() -> World {
    let mut world = World::new();
    world.snapshot = Some(snapshot(false, false, 5));
    world
}

fn text(world: &World, words: &[&str]) -> Answer {
    let mut line = vec!["--format", "text"];
    line.extend_from_slice(words);
    versionator_in(world, "/repo", &line, false)
}

#[test]
fn test_output_version_on_a_tag_is_the_tag_in_text() {
    let answer = text(&on_tag(), &["output", "version"]);
    assert_eq!(answer.out, "v1.2.3\n");
    assert_eq!(answer.err, "");
    assert_eq!(answer.status(), 0);
}

#[test]
fn test_output_version_past_a_tag_is_a_dev_version_in_text() {
    let answer = text(&past_tag(), &["output", "version"]);
    assert_eq!(answer.out, "v1.2.4-dev.5+gabc1234\n");
}

#[test]
fn test_output_version_json_is_the_stamp_and_its_parts() {
    let answer = versionator_in(&past_tag(), "/repo", &["output", "version"], false);
    let json: serde_json::Value = serde_json::from_str(&answer.out).unwrap();
    assert_eq!(json["stamp"], "v1.2.4-dev.5+gabc1234");
    assert_eq!(json["parts"]["commits_since"], 5);
    assert_eq!(json["parts"]["on_tag"], false);
}

#[test]
fn test_off_a_terminal_the_default_is_json_and_on_one_it_is_text() {
    let world = on_tag();
    let piped = versionator_in(&world, "/repo", &["output", "version"], false);
    assert!(piped.out.starts_with('{'), "{}", piped.out);
    let terminal = versionator_in(&world, "/repo", &["output", "version"], true);
    assert_eq!(terminal.out, "v1.2.3\n");
}

#[test]
fn test_a_template_is_rendered_in_text_and_carried_in_json() {
    let world = on_tag();
    let answer = text(&world, &["output", "version", "-t", "{{major}}.{{minor}}"]);
    assert_eq!(answer.out, "1.2\n");
    let json = versionator_in(
        &world,
        "/repo",
        &["--format", "json", "output", "version", "-t", "{{major}}"],
        false,
    );
    let json: serde_json::Value = serde_json::from_str(&json.out).unwrap();
    assert_eq!(json["rendered"], "1");
    assert_eq!(json["stamp"], "v1.2.3");
}

#[test]
fn test_set_makes_a_variable_and_a_malformed_set_is_refused() {
    let world = on_tag();
    let set = text(
        &world,
        &["output", "version", "-t", "{{Env}}", "--set", "Env=prod"],
    );
    assert_eq!(set.out, "prod\n");
    let bad = text(&world, &["output", "version", "--set", "Env"]);
    assert_eq!(bad.status(), 48);
    assert!(bad.err.contains("Env"), "{}", bad.err);
}

#[test]
fn test_ignore_untracked_reaches_the_repository_query() {
    let world = on_tag();
    text(&world, &["--ignore-untracked", "output", "version"]);
    assert_eq!(
        world.queried.borrow()[0].1,
        versionator_ports::DirtyCounts::Tracked
    );
}

#[test]
fn test_no_version_file_is_refused_with_its_fix() {
    let mut world = on_tag();
    world.version_path = None;
    let answer = text(&world, &["output", "version"]);
    assert_eq!(answer.status(), 48);
    assert_eq!(answer.out, "");
    assert!(answer.err.contains("no VERSION file"), "{}", answer.err);
    assert!(answer.err.contains("fix:"), "{}", answer.err);
}

#[test]
fn test_a_version_file_that_is_not_a_version_is_a_failure() {
    let mut world = on_tag();
    world.version_text = "nonsense".to_string();
    assert_eq!(text(&world, &["output", "version"]).status(), 32);
}

#[test]
fn test_a_warning_is_said_on_stderr_and_the_answer_stays_clean() {
    let mut world = on_tag();
    world.version_text = "v1.2.3".to_string();
    let answer = text(&world, &["output", "version"]);
    assert_eq!(answer.out, "v1.2.3\n");
    assert!(answer.err.contains("warning"), "{}", answer.err);
    assert_eq!(answer.status(), 0);
}

#[test]
fn test_detailed_exitcode_makes_the_answer_16() {
    let answer = text(&on_tag(), &["--detailed-exitcode", "output", "version"]);
    assert_eq!(answer.status(), 16);
}

#[test]
fn test_config_vars_lists_the_variables_as_name_equals_value() {
    let answer = text(&on_tag(), &["config", "vars"]);
    assert!(answer.out.contains("major=1\n"), "{}", answer.out);
    assert!(answer.out.contains("short_hash=abc1234\n"));
    assert_eq!(answer.status(), 0);
}

#[test]
fn test_config_vars_json_is_an_object_of_the_variables() {
    let answer = versionator_in(
        &on_tag(),
        "/repo",
        &["--format", "json", "config", "vars"],
        false,
    );
    let json: serde_json::Value = serde_json::from_str(&answer.out).unwrap();
    assert_eq!(json["variables"]["major"], "1");
}

#[test]
fn test_output_ci_prints_the_providers_variables() {
    let answer = text(
        &on_tag(),
        &["output", "ci", "--provider", "shell", "--prefix", "APP_"],
    );
    assert!(
        answer.out.contains("export APP_VERSION=\"v1.2.3\"\n"),
        "{}",
        answer.out
    );
}

#[test]
fn test_output_ci_with_an_unknown_provider_is_refused_naming_the_choices() {
    let answer = text(&on_tag(), &["output", "ci", "--provider", "bamboo"]);
    assert_eq!(answer.status(), 48);
    assert!(answer.err.contains("github"), "{}", answer.err);
}

#[test]
fn test_output_ci_to_a_file_prints_nothing_in_text_and_names_the_file_in_json() {
    let world = on_tag();
    let text_answer = text(
        &world,
        &["output", "ci", "--provider", "shell", "-o", "v.env"],
    );
    assert_eq!(text_answer.out, "");
    let json = versionator_in(
        &world,
        "/repo",
        &[
            "--format",
            "json",
            "output",
            "ci",
            "--provider",
            "shell",
            "-o",
            "v.env",
        ],
        false,
    );
    let json: serde_json::Value = serde_json::from_str(&json.out).unwrap();
    assert_eq!(json["written"], "/repo/v.env");
    assert_eq!(json["provider"], "shell");
}

#[test]
fn test_output_emit_renders_a_format() {
    let answer = text(&on_tag(), &["output", "emit", "python"]);
    assert!(
        answer.out.contains("__version__ = \"1.2.3\""),
        "{}",
        answer.out
    );
}

#[test]
fn test_output_emit_with_an_unknown_format_is_refused() {
    let answer = text(&on_tag(), &["output", "emit", "invalid-format"]);
    assert_eq!(answer.status(), 48);
    assert!(answer.err.contains("unsupported"), "{}", answer.err);
}

#[test]
fn test_output_emit_with_nothing_to_emit_is_refused() {
    assert_eq!(text(&on_tag(), &["output", "emit"]).status(), 48);
}

#[test]
fn test_output_emit_takes_a_template_and_a_template_file() {
    let world = on_tag();
    world.file("/repo/t.tmpl", "from file {{major}}");
    assert_eq!(
        text(&world, &["output", "emit", "-t", "x{{major}}"]).out,
        "x1"
    );
    assert_eq!(
        text(&world, &["output", "emit", "--template-file", "t.tmpl"]).out,
        "from file 1"
    );
    assert_ne!(
        text(&world, &["output", "emit", "--template-file", "nope.tmpl"]).status(),
        0
    );
}

#[test]
fn test_output_emit_dump_prints_the_template_and_needs_no_repository() {
    let mut world = on_tag();
    world.version_path = None;
    let answer = text(&world, &["output", "emit", "dump", "python"]);
    assert!(
        answer.out.contains("{{major_minor_patch}}"),
        "{}",
        answer.out
    );
    assert_eq!(answer.status(), 0);
}

#[test]
fn test_an_unknown_flag_is_refused() {
    assert_eq!(
        text(&on_tag(), &["output", "version", "--prerelease", "alpha"]).status(),
        48
    );
}

#[test]
fn test_a_failure_is_a_json_document_under_json() {
    let mut world = on_tag();
    world.version_path = None;
    let answer = versionator_in(
        &world,
        "/repo",
        &["--format", "json", "output", "version"],
        false,
    );
    assert_eq!(answer.status(), 48);
    assert_eq!(answer.out, "");
    let json: serde_json::Value = serde_json::from_str(&answer.err).unwrap();
    assert_eq!(json["code"], "versionator-app-no-version-file");
}

#[test]
fn test_the_help_of_ci_names_the_providers() {
    let answer = versionator_in(&on_tag(), "/repo", &["output", "ci", "--help"], false);
    assert!(
        answer
            .out
            .contains("github, gitlab, azure, circleci, jenkins, shell"),
        "{}",
        answer.out
    );
}

#[test]
fn test_a_word_that_is_not_the_format_flag_does_not_choose_the_format() {
    let answer = versionator_in(&on_tag(), "/repo", &["bogus", "text"], false);
    assert_eq!(answer.status(), 48);
    assert!(
        answer.err.trim_start().starts_with('{'),
        "json off a terminal: {}",
        answer.err
    );
}

struct Broken;

impl std::io::Write for Broken {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe))
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn test_an_answer_that_cannot_be_written_is_a_failure() {
    let world = on_tag();
    let app = world.app("/repo");
    let sources = crate::tests::catalogs();
    let context = crate::Context {
        version: "1",
        args: ["versionator", "--format", "text", "output", "version"]
            .map(std::ffi::OsString::from)
            .to_vec(),
        stdout_is_terminal: false,
        app: &app,
        catalogs: &sources,
        config_schema: "{}",
    };
    let mut err = Vec::new();
    let ended = crate::run(&context, &mut Broken, &mut err);
    assert_eq!(ended.statuses.code(ended.exit), 32);
    assert!(String::from_utf8(err).unwrap().contains("could not write"));
}

fn ready() -> World {
    let mut world = World::new();
    world.version_text = "1.3.0\n".to_string();
    world.changes = vec![std::path::PathBuf::from("/repo/VERSION")];
    world
}

fn version_file(world: &World) -> String {
    world.files.borrow()[&std::path::PathBuf::from("/repo/VERSION")].clone()
}

#[test]
fn test_set_writes_the_version_and_says_so() {
    let world = on_tag();
    let answer = text(&world, &["set", "2.0.0"]);
    assert_eq!(answer.status(), 0);
    assert!(
        answer.out.contains("Set version 1.2.3 -> 2.0.0"),
        "{}",
        answer.out
    );
    assert!(answer.out.contains("Wrote VERSION"));
    assert_eq!(version_file(&world), "2.0.0\n");
    let json = versionator_in(
        &world,
        "/repo",
        &["--format", "json", "set", "2.1.0"],
        false,
    );
    let json: serde_json::Value = serde_json::from_str(&json.out).unwrap();
    assert_eq!(json["to"], "2.1.0");
    assert_eq!(json["written"][0], "VERSION");
}

#[test]
fn test_set_refuses_what_is_not_a_version() {
    let answer = text(&on_tag(), &["set", "1.0.*"]);
    assert_eq!(answer.status(), 48);
}

#[test]
fn test_bump_takes_each_level_and_each_direction() {
    for (words, expected) in [
        (["bump", "major", "increment"], "2.0.0\n"),
        (["bump", "minor", "increment"], "1.3.0\n"),
        (["bump", "patch", "increment"], "1.2.4\n"),
        (["bump", "major", "decrement"], "0.0.0\n"),
        (["bump", "minor", "decrement"], "1.1.0\n"),
        (["bump", "patch", "decrement"], "1.2.2\n"),
    ] {
        let world = on_tag();
        let answer = text(&world, &words);
        assert_eq!(answer.status(), 0, "{words:?} {}", answer.err);
        assert_eq!(version_file(&world), expected, "{words:?}");
    }
}

#[test]
fn test_bump_says_what_it_did_and_what_it_would_do() {
    let world = on_tag();
    let done = text(&world, &["bump", "minor", "increment"]);
    assert_eq!(done.out, "Bumped 1.2.3 -> 1.3.0 (minor)\n");
    let dry = text(&on_tag(), &["bump", "--dry-run", "minor", "increment"]);
    assert_eq!(dry.out, "Would bump 1.2.3 -> 1.3.0 (minor)\n");
}

#[test]
fn test_a_level_needs_its_direction() {
    assert_eq!(text(&on_tag(), &["bump", "minor"]).status(), 48);
}

#[test]
fn test_bump_from_the_commits_says_when_nothing_moves() {
    let mut world = past_tag();
    world.messages = vec!["chore: tidy".to_string()];
    let answer = text(&world, &["bump"]);
    assert!(
        answer.out.starts_with("No bump: no commit asks for a bump"),
        "{}",
        answer.out
    );
    world.messages = vec!["feat: new".to_string()];
    let answer = text(&world, &["bump", "--mode", "conventional"]);
    assert_eq!(answer.out, "Bumped 1.2.3 -> 1.3.0 (minor)\n");
}

#[test]
fn test_a_bump_below_zero_is_a_failure() {
    let mut world = on_tag();
    world.version_text = "0.0.0\n".to_string();
    assert_eq!(text(&world, &["bump", "patch", "decrement"]).status(), 32);
}

#[test]
fn test_release_says_what_it_committed_tagged_and_branched() {
    let world = ready();
    let answer = text(&world, &["release"]);
    assert_eq!(answer.status(), 0, "{}", answer.err);
    assert_eq!(
        answer.out,
        "Committed VERSION file\nCreated tag v1.3.0\nRelease branch release/v1.3.0\n"
    );
}

#[test]
fn test_release_lists_the_files_when_there_are_more_than_version() {
    let mut world = ready();
    world.settings.updates = vec![versionator_ports::Update {
        file: "package.json".to_string(),
        path: "version".to_string(),
        template: "{{MajorMinorPatch}}".to_string(),
        format: None,
    }];
    world.file("/repo/package.json", "x");
    let answer = text(&world, &["release", "--no-branch", "-m", "msg"]);
    assert!(answer.out.contains("Updated 1 file(s)\n"), "{}", answer.out);
    assert!(
        answer.out.contains("Committed: package.json, VERSION\n"),
        "{}",
        answer.out
    );
    assert!(!answer.out.contains("branch"));
    assert!(world
        .calls
        .borrow()
        .iter()
        .any(|c| c.contains("tag v1.3.0 msg")));
}

#[test]
fn test_release_push_names_the_remote_and_release_alone_pushes_nothing() {
    let world = ready();
    let answer = text(
        &world,
        &["release", "push", "--remote", "upstream", "--force"],
    );
    assert!(answer.out.contains("Pushed to upstream"), "{}", answer.out);
    assert!(world
        .calls
        .borrow()
        .iter()
        .any(|c| c.starts_with("push upstream") && c.ends_with("force=true")));
    let plain = ready();
    text(&plain, &["release"]);
    assert!(!plain.calls.borrow().iter().any(|c| c.starts_with("push")));
}

#[test]
fn test_releasing_a_tagged_commit_says_it_is_there() {
    let world = World::new();
    world.tags.borrow_mut().insert(
        "v1.2.3".to_string(),
        versionator_app::fakes::HASH.to_string(),
    );
    world.branches.borrow_mut().insert(
        "release/v1.2.3".to_string(),
        versionator_app::fakes::HASH.to_string(),
    );
    let answer = text(&world, &["release"]);
    assert!(
        answer.out.contains("Tag v1.2.3 is already at HEAD"),
        "{}",
        answer.out
    );
}

#[test]
fn test_a_dirty_tree_is_refused_naming_the_files() {
    let mut world = ready();
    world
        .changes
        .push(std::path::PathBuf::from("/repo/dirty.txt"));
    let answer = text(&world, &["release"]);
    assert_eq!(answer.status(), 48);
    assert!(answer.err.contains("dirty.txt"), "{}", answer.err);
}

#[test]
fn test_init_writes_the_files_and_names_them() {
    let world = World::new();
    let answer = text(&world, &["init", "--version", "2.0.0", "--config"]);
    assert_eq!(answer.out, "Created VERSION\nCreated .versionator.yaml\n");
    let again = text(&world, &["init"]);
    assert_eq!(again.status(), 48);
    let forced = text(&world, &["init", "--force"]);
    assert_eq!(forced.status(), 0);
}

#[test]
fn test_the_help_of_release_names_its_flags_and_push() {
    let answer = versionator_in(&on_tag(), "/repo", &["release", "--help"], false);
    for word in ["--message", "--no-branch", "--force", "push"] {
        assert!(answer.out.contains(word), "{word}");
    }
}

#[test]
fn test_version_is_the_programs_own_in_json_and_in_text() {
    let json = versionator_in(&on_tag(), "/repo", &["--format", "json", "version"], false);
    let json: serde_json::Value = serde_json::from_str(&json.out).unwrap();
    assert_eq!(json["version"], "9.9.9");
    assert_eq!(json["name"], "versionator");
    assert_eq!(text(&on_tag(), &["version"]).out, "versionator 9.9.9\n");
}
