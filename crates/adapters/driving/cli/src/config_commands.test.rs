use versionator_app::fakes::{World, HASH};
use versionator_ports::{ConfigEdit, ConfigValue, Update};

use crate::tests::{versionator_in, Answer};

fn text(world: &World, words: &[&str]) -> Answer {
    let mut line = vec!["--format", "text"];
    line.extend_from_slice(words);
    versionator_in(world, "/repo", &line, false)
}

/// The edits one command line asks of the configuration.
fn edits_of(words: &[&str]) -> Vec<ConfigEdit> {
    let mut world = World::new();
    world.settings.custom = vec![("A".to_string(), "1".to_string())];
    world.settings.updates = vec![Update {
        file: "a.json".to_string(),
        path: "version".to_string(),
        template: "t".to_string(),
        format: None,
    }];
    let answer = text(&world, words);
    assert_eq!(answer.status(), 0, "{words:?}: {}", answer.err);
    let edits = world.config_edits.borrow().clone();
    edits
}

#[test]
fn test_every_config_command_asks_the_configuration_for_what_it_says() {
    for (words, expected) in [
        (
            vec!["config", "prefix", "set", "V"],
            vec![ConfigEdit::set(&["prefix"], "V")],
        ),
        (
            vec!["config", "prefix", "enable"],
            vec![ConfigEdit::set(&["prefix"], "v")],
        ),
        (
            vec!["config", "prefix", "disable"],
            vec![ConfigEdit::set(&["prefix"], "")],
        ),
        (
            vec!["config", "custom", "set", "K", "V"],
            vec![ConfigEdit::set(&["custom", "K"], "V")],
        ),
        (
            vec!["config", "custom", "delete", "A"],
            vec![ConfigEdit::remove(&["custom", "A"])],
        ),
        (
            vec!["config", "dirty", "set", "tracked"],
            vec![ConfigEdit::set(&["dirty", "counts"], "tracked")],
        ),
        (
            vec!["config", "release", "branch", "none"],
            vec![ConfigEdit::set(&["release", "branch"], "none")],
        ),
        (
            vec!["config", "release", "set", "branch-prefix", "rel/"],
            vec![ConfigEdit::set(&["release", "branchPrefix"], "rel/")],
        ),
        (
            vec!["config", "stamp", "reset", "prerelease"],
            vec![ConfigEdit::remove(&["stamp", "prerelease"])],
        ),
        (
            vec!["config", "updates", "remove", "1"],
            vec![ConfigEdit::remove(&["updates"])],
        ),
    ] {
        assert_eq!(edits_of(&words), expected, "{words:?}");
    }
}

#[test]
fn test_what_the_config_commands_only_read_writes_nothing_and_says_it() {
    let mut world = World::new();
    world.settings.custom = vec![("A".to_string(), "1".to_string())];
    for (words, said) in [
        (vec!["config", "prefix", "status"], "Prefix: ENABLED (v)"),
        (vec!["config", "custom", "get", "A"], "1"),
        (vec!["config", "custom", "list"], "A=1"),
        (vec!["config", "dirty", "status"], "dirty.counts: all"),
        (
            vec!["config", "release", "status"],
            "release.branch: create",
        ),
        (vec!["config", "stamp", "list"], "metadata 1:"),
        (vec!["config", "updates", "list"], ""),
        (
            vec!["config", "prerelease", "status"],
            "Pre-release: (none)",
        ),
        (vec!["config", "metadata", "status"], "Metadata: (none)"),
    ] {
        let answer = text(&world, &words);
        assert_eq!(answer.status(), 0, "{words:?}: {}", answer.err);
        assert!(answer.out.contains(said), "{words:?}: {}", answer.out);
    }
    assert!(world.config_edits.borrow().is_empty());
}

#[test]
fn test_prerelease_and_metadata_set_and_clear_write_the_version_file() {
    for (words, expected) in [
        (vec!["config", "prerelease", "set", "rc.1"], "1.2.3-rc.1\n"),
        (vec!["config", "metadata", "set", "b.5"], "1.2.3+b.5\n"),
        (vec!["config", "prerelease", "clear"], "1.2.3\n"),
        (vec!["config", "metadata", "clear"], "1.2.3\n"),
    ] {
        let world = World::new();
        let answer = text(&world, &words);
        assert_eq!(answer.status(), 0, "{words:?}: {}", answer.err);
        assert_eq!(
            world.files.borrow()[&std::path::PathBuf::from("/repo/VERSION")],
            expected,
            "{words:?}"
        );
    }
}

#[test]
fn test_a_prerelease_set_does_not_touch_the_metadata_nor_the_other_way_round() {
    let mut world = World::new();
    world.version_text = "1.2.3-a+b\n".to_string();
    text(&world, &["config", "prerelease", "set", "c"]);
    assert_eq!(
        world.files.borrow()[&std::path::PathBuf::from("/repo/VERSION")],
        "1.2.3-c+b\n"
    );
    let mut other = World::new();
    other.version_text = "1.2.3-a+b\n".to_string();
    text(&other, &["config", "metadata", "set", "d"]);
    assert_eq!(
        other.files.borrow()[&std::path::PathBuf::from("/repo/VERSION")],
        "1.2.3-a+d\n"
    );
}

#[test]
fn test_stamp_add_carries_its_target_conditions_and_value() {
    let world = World::new();
    let answer = text(
        &world,
        &[
            "config",
            "stamp",
            "add",
            "prerelease",
            "--when",
            "dirty",
            "--when",
            "branch:x/*",
            "--value",
            "wip",
        ],
    );
    assert_eq!(answer.status(), 0, "{}", answer.err);
    let edits = world.config_edits.borrow();
    let [ConfigEdit::Set {
        path,
        value: ConfigValue::List(rules),
    }] = &edits[..]
    else {
        panic!()
    };
    assert_eq!(path, &["stamp".to_string(), "prerelease".to_string()]);
    let ConfigValue::Map(rule) = &rules[0] else {
        panic!()
    };
    let ConfigValue::List(when) = &rule[0].1 else {
        panic!()
    };
    assert_eq!(when.len(), 2);
    assert_eq!(rule[1].1, ConfigValue::Text("wip".to_string()));
}

#[test]
fn test_stamp_remove_takes_the_number_it_is_given() {
    let world = World::new();
    text(&world, &["config", "stamp", "remove", "metadata", "2"]);
    let edits = world.config_edits.borrow();
    let [ConfigEdit::Set {
        value: ConfigValue::List(rules),
        ..
    }] = &edits[..]
    else {
        panic!()
    };
    assert_eq!(rules.len(), 2, "one of the three defaults is gone");
}

#[test]
fn test_updates_add_carries_its_file_path_template_and_format() {
    let world = World::new();
    let answer = text(
        &world,
        &[
            "config",
            "updates",
            "add",
            "--file",
            "p.toml",
            "--path",
            "package.version",
            "--template",
            "{{Major}}",
            "--file-format",
            "toml",
        ],
    );
    assert_eq!(answer.status(), 0, "{}", answer.err);
    let edits = world.config_edits.borrow();
    let [ConfigEdit::Set {
        value: ConfigValue::List(updates),
        ..
    }] = &edits[..]
    else {
        panic!()
    };
    let ConfigValue::Map(entries) = &updates[0] else {
        panic!()
    };
    let get = |name: &str| {
        entries
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
    };
    assert_eq!(get("file"), Some(ConfigValue::Text("p.toml".to_string())));
    assert_eq!(
        get("path"),
        Some(ConfigValue::Text("package.version".to_string()))
    );
    assert_eq!(
        get("template"),
        Some(ConfigValue::Text("{{Major}}".to_string()))
    );
    assert_eq!(get("format"), Some(ConfigValue::Text("toml".to_string())));
}

#[test]
fn test_config_answers_are_json_with_the_lines_and_the_files_written() {
    let world = World::new();
    let answer = versionator_in(
        &world,
        "/repo",
        &["--format", "json", "config", "custom", "set", "K", "V"],
        false,
    );
    let json: serde_json::Value = serde_json::from_str(&answer.out).unwrap();
    assert_eq!(json["lines"][0], "Set K=V");
    assert_eq!(json["wrote"][0], ".versionator.yaml");
}

#[test]
fn test_a_custom_variable_that_is_not_set_is_not_found_with_its_fix() {
    let answer = text(&World::new(), &["config", "custom", "get", "Nope"]);
    assert_eq!(answer.status(), 48);
    assert!(answer.err.contains("not found"), "{}", answer.err);
    assert!(answer.err.contains("fix:"), "{}", answer.err);
}

#[test]
fn test_each_config_group_lists_its_commands_in_its_help() {
    for (group, words) in [
        ("prefix", vec!["set", "enable", "disable", "status"]),
        ("custom", vec!["set", "get", "list", "delete"]),
        ("prerelease", vec!["set", "clear", "status"]),
        ("metadata", vec!["set", "clear", "status"]),
        ("stamp", vec!["list", "add", "remove", "reset"]),
        ("dirty", vec!["set", "status"]),
        ("release", vec!["branch", "set", "status"]),
        ("updates", vec!["list", "add", "remove"]),
    ] {
        let help = versionator_in(&World::new(), "/repo", &["config", group, "--help"], false).out;
        for word in words {
            assert!(help.contains(word), "{group} {word}: {help}");
        }
    }
    let config = versionator_in(&World::new(), "/repo", &["config", "--help"], false).out;
    for group in [
        "vars",
        "prefix",
        "custom",
        "prerelease",
        "metadata",
        "stamp",
        "dirty",
        "release",
        "updates",
    ] {
        assert!(config.contains(group), "{group}");
    }
}

#[test]
fn test_a_config_group_without_a_command_shows_help_and_is_refused() {
    let answer = text(&World::new(), &["config", "stamp"]);
    assert_eq!(answer.status(), 48);
}

#[test]
fn test_the_help_of_each_argument_says_what_it_takes() {
    let help = versionator_in(
        &World::new(),
        "/repo",
        &["config", "stamp", "add", "--help"],
        false,
    )
    .out;
    assert!(
        help.contains("--when") && help.contains("--value"),
        "{help}"
    );
    let custom = versionator_in(
        &World::new(),
        "/repo",
        &["config", "custom", "set", "--help"],
        false,
    )
    .out;
    assert!(custom.contains("The variable's name"), "{custom}");
}

#[test]
fn test_completion_is_made_for_each_shell_and_refused_for_others() {
    for (shell, marker) in [
        ("bash", "complete -F _versionator"),
        ("zsh", "#compdef versionator"),
        ("fish", "complete -c versionator"),
        ("powershell", "Register-ArgumentCompleter"),
    ] {
        let answer = text(&World::new(), &["support", "completion", shell]);
        assert_eq!(answer.status(), 0, "{shell}");
        assert!(
            answer.out.contains(marker),
            "{shell}: {}",
            &answer.out[..answer.out.len().min(200)]
        );
    }
    assert_eq!(
        text(&World::new(), &["support", "completion", "tcsh"]).status(),
        48
    );
    assert_eq!(text(&World::new(), &["support", "completion"]).status(), 48);
}

#[test]
fn test_the_schema_is_json_whatever_the_format_and_names_the_program() {
    for format in ["text", "json"] {
        let answer = versionator_in(
            &World::new(),
            "/repo",
            &["--format", format, "support", "schema"],
            false,
        );
        let json: serde_json::Value = serde_json::from_str(&answer.out).unwrap();
        assert_eq!(json["name"], "versionator", "{format}");
        assert!(answer.out.ends_with("}\n"));
    }
}

#[test]
fn test_the_schema_writes_to_a_file_when_asked_and_prints_nothing() {
    let world = World::new();
    let answer = text(&world, &["support", "schema", "--output", "schema.json"]);
    assert_eq!(answer.out, "");
    let written = world.files.borrow()[&std::path::PathBuf::from("/repo/schema.json")].clone();
    assert!(written.contains("\"name\": \"versionator\""));
}

#[test]
fn test_the_schema_option_prints_the_configuration_schema_the_root_gave() {
    let answer = text(&World::new(), &["support", "schema", "--config"]);
    assert_eq!(answer.out, "{}\n");
}

#[test]
fn test_the_schema_leaves_help_and_version_out_of_every_flag_list() {
    let answer = text(&World::new(), &["support", "schema"]);
    let json: serde_json::Value = serde_json::from_str(&answer.out).unwrap();
    let flags: Vec<&str> = json["globalFlags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert!(
        !flags.contains(&"help") && !flags.contains(&"version"),
        "{flags:?}"
    );
    let bump = json["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "bump")
        .unwrap();
    let bump_flags: Vec<&str> = bump["flags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert!(!bump_flags.contains(&"help"), "{bump_flags:?}");
    let args: Vec<&str> = bump["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert_eq!(args, ["level", "direction"]);
}

#[test]
fn test_a_tagged_world_is_unaffected_by_the_config_commands_it_does_not_run() {
    let world = World::new();
    world
        .tags
        .borrow_mut()
        .insert("v1.2.3".to_string(), HASH.to_string());
    assert_eq!(text(&world, &["config", "dirty", "status"]).status(), 0);
}
