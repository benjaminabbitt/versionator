use std::path::PathBuf;

use versionator_ports::{ConfigEdit, ConfigValue, Update};
use versionator_stamp::{Condition, Rule, Target, Template};

use crate::fakes::World;
use crate::{
    ConfigCommand as C, ConfigDone, CustomCommand, DeclaredCommand, DeclaredPart, DirtyCommand,
    Error, Options, PrefixCommand, ReleaseCommand, StampCommand, UpdatesCommand,
};

fn run(world: &World, command: C) -> Result<ConfigDone, Error> {
    world.app("/repo").config(Options::default(), &command)
}

fn key(path: &[&str]) -> Vec<String> {
    path.iter().map(|k| k.to_string()).collect()
}

fn text(value: &str) -> ConfigValue {
    ConfigValue::Text(value.to_string())
}

fn edits(world: &World) -> Vec<ConfigEdit> {
    world.config_edits.borrow().clone()
}

#[test]
fn test_the_prefix_is_set_enabled_disabled_and_shown() {
    let world = World::new();
    run(&world, C::Prefix(PrefixCommand::Set("V".to_string()))).unwrap();
    run(&world, C::Prefix(PrefixCommand::Enable)).unwrap();
    run(&world, C::Prefix(PrefixCommand::Disable)).unwrap();
    assert_eq!(
        edits(&world),
        [
            ConfigEdit::Set {
                path: key(&["prefix"]),
                value: text("V")
            },
            ConfigEdit::Set {
                path: key(&["prefix"]),
                value: text("v")
            },
            ConfigEdit::Set {
                path: key(&["prefix"]),
                value: text("")
            },
        ]
    );
    assert_eq!(
        run(&world, C::Prefix(PrefixCommand::Status)).unwrap().lines,
        ["Prefix: ENABLED (v)"]
    );
    let mut none = World::new();
    none.settings.prefix = None;
    assert_eq!(
        run(&none, C::Prefix(PrefixCommand::Status)).unwrap().lines,
        ["Prefix: DISABLED"]
    );
    none.settings.prefix = Some(String::new());
    assert_eq!(
        run(&none, C::Prefix(PrefixCommand::Status)).unwrap().lines,
        ["Prefix: DISABLED"]
    );
}

#[test]
fn test_a_prefix_other_than_v_is_refused_and_nothing_is_written() {
    let world = World::new();
    let error = run(
        &world,
        C::Prefix(PrefixCommand::Set("release-".to_string())),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        Error::InvalidArgument { name: "prefix", .. }
    ));
    assert_eq!(edits(&world), []);
}

#[test]
fn test_a_custom_variable_is_set_got_listed_and_deleted() {
    let mut world = World::new();
    world.settings.custom = vec![
        ("A".to_string(), "1".to_string()),
        ("B".to_string(), "2".to_string()),
    ];
    run(
        &world,
        C::Custom(CustomCommand::Set {
            key: "Env".to_string(),
            value: "prod".to_string(),
        }),
    )
    .unwrap();
    run(
        &world,
        C::Custom(CustomCommand::Delete {
            key: "A".to_string(),
        }),
    )
    .unwrap();
    assert_eq!(
        edits(&world),
        [
            ConfigEdit::Set {
                path: key(&["custom", "Env"]),
                value: text("prod")
            },
            ConfigEdit::Remove {
                path: key(&["custom", "A"])
            },
        ]
    );
    assert_eq!(
        run(
            &world,
            C::Custom(CustomCommand::Get {
                key: "B".to_string()
            })
        )
        .unwrap()
        .lines,
        ["2"]
    );
    assert_eq!(
        run(&world, C::Custom(CustomCommand::List)).unwrap().lines,
        ["A=1", "B=2"]
    );
}

#[test]
fn test_a_custom_variable_that_is_not_set_is_not_found_and_deleting_it_is_fine() {
    let world = World::new();
    let error = run(
        &world,
        C::Custom(CustomCommand::Get {
            key: "Nope".to_string(),
        }),
    )
    .unwrap_err();
    assert_eq!(
        error,
        Error::CustomNotFound {
            key: "Nope".to_string()
        }
    );
    assert!(run(
        &world,
        C::Custom(CustomCommand::Delete {
            key: "Nope".to_string()
        })
    )
    .is_ok());
}

#[test]
fn test_a_migration_is_said_and_the_file_is_named() {
    let mut world = World::new();
    world.config_migrates = true;
    let done = run(
        &world,
        C::Custom(CustomCommand::Set {
            key: "A".to_string(),
            value: "1".to_string(),
        }),
    )
    .unwrap();
    assert!(
        done.lines[0].starts_with("Migrated .versionator.yaml")
            || done.lines[0].contains("schema version 1"),
        "{:?}",
        done.lines
    );
    assert_eq!(done.wrote, [PathBuf::from("/repo/.versionator.yaml")]);
}

#[test]
fn test_the_declared_prerelease_and_metadata_are_written_to_version() {
    let world = World::new();
    let done = run(
        &world,
        C::Declared(
            DeclaredPart::Prerelease,
            DeclaredCommand::Set("beta.1".to_string()),
        ),
    )
    .unwrap();
    assert_eq!(
        world.files.borrow()[&PathBuf::from("/repo/VERSION")],
        "1.2.3-beta.1\n"
    );
    assert_eq!(done.lines, ["Pre-release is now 1.2.3-beta.1"]);
    let metadata = World::new();
    run(
        &metadata,
        C::Declared(
            DeclaredPart::Metadata,
            DeclaredCommand::Set("build.7".to_string()),
        ),
    )
    .unwrap();
    assert_eq!(
        metadata.files.borrow()[&PathBuf::from("/repo/VERSION")],
        "1.2.3+build.7\n"
    );
}

#[test]
fn test_clearing_the_declared_parts_and_showing_them() {
    let mut world = World::new();
    world.version_text = "1.2.3-rc.1+b.5\n".to_string();
    let status = run(
        &world,
        C::Declared(DeclaredPart::Prerelease, DeclaredCommand::Status),
    )
    .unwrap();
    assert_eq!(status.lines, ["Pre-release: rc.1"]);
    let status = run(
        &world,
        C::Declared(DeclaredPart::Metadata, DeclaredCommand::Status),
    )
    .unwrap();
    assert_eq!(status.lines, ["Metadata: b.5"]);
    run(
        &world,
        C::Declared(DeclaredPart::Prerelease, DeclaredCommand::Clear),
    )
    .unwrap();
    assert_eq!(
        world.files.borrow()[&PathBuf::from("/repo/VERSION")],
        "1.2.3+b.5\n"
    );
    run(
        &world,
        C::Declared(DeclaredPart::Metadata, DeclaredCommand::Clear),
    )
    .unwrap();
    assert_eq!(
        world.files.borrow()[&PathBuf::from("/repo/VERSION")],
        "1.2.3-rc.1\n"
    );
    let none = World::new();
    assert_eq!(
        run(
            &none,
            C::Declared(DeclaredPart::Metadata, DeclaredCommand::Status)
        )
        .unwrap()
        .lines,
        ["Metadata: (none)"]
    );
}

#[test]
fn test_a_declared_value_that_is_not_identifiers_is_refused() {
    let world = World::new();
    let error = run(
        &world,
        C::Declared(
            DeclaredPart::Prerelease,
            DeclaredCommand::Set("a b".to_string()),
        ),
    )
    .unwrap_err();
    assert!(matches!(error, Error::InvalidVersion { .. }));
    assert!(world.files.borrow().is_empty());
}

#[test]
fn test_stamp_rules_are_listed_by_target_and_number() {
    let world = World::new();
    let lines = run(&world, C::Stamp(StampCommand::List)).unwrap().lines;
    assert_eq!(lines[0], "metadata 1: off-tag -> g{short_hash}");
    assert_eq!(lines.len(), 3);
}

#[test]
fn test_adding_a_rule_writes_the_whole_list_with_the_defaults_kept() {
    let world = World::new();
    run(
        &world,
        C::Stamp(StampCommand::Add {
            target: "metadata".to_string(),
            when: vec!["clean".to_string()],
            value: "x".to_string(),
        }),
    )
    .unwrap();
    let [ConfigEdit::Set {
        path,
        value: ConfigValue::List(rules),
    }] = &edits(&world)[..]
    else {
        panic!()
    };
    assert_eq!(path, &key(&["stamp", "metadata"]));
    assert_eq!(rules.len(), 4, "the three defaults and the new one");
}

#[test]
fn test_a_rule_with_a_condition_that_is_not_one_is_refused() {
    let world = World::new();
    let error = run(
        &world,
        C::Stamp(StampCommand::Add {
            target: "metadata".to_string(),
            when: vec!["sometimes".to_string()],
            value: "x".to_string(),
        }),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        Error::InvalidArgument {
            name: "condition",
            ..
        }
    ));
    let target = run(
        &world,
        C::Stamp(StampCommand::Reset {
            target: "build".to_string(),
        }),
    )
    .unwrap_err();
    assert!(matches!(
        target,
        Error::InvalidArgument {
            name: "rule target",
            ..
        }
    ));
}

#[test]
fn test_removing_a_rule_writes_the_list_without_it_and_a_number_out_of_range_is_refused() {
    let mut world = World::new();
    world.settings.template = Template::from_rules(vec![
        Rule::new(vec![Condition::Dirty], Target::Metadata, "a"),
        Rule::new(vec![], Target::Metadata, "b"),
    ])
    .unwrap();
    run(
        &world,
        C::Stamp(StampCommand::Remove {
            target: "metadata".to_string(),
            number: 1,
        }),
    )
    .unwrap();
    let [ConfigEdit::Set {
        value: ConfigValue::List(rules),
        ..
    }] = &edits(&world)[..]
    else {
        panic!()
    };
    assert_eq!(rules.len(), 1);
    for number in [0, 3] {
        let error = run(
            &world,
            C::Stamp(StampCommand::Remove {
                target: "metadata".to_string(),
                number,
            }),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            Error::InvalidArgument {
                name: "rule number",
                ..
            }
        ));
    }
}

#[test]
fn test_resetting_a_target_removes_its_key() {
    let world = World::new();
    run(
        &world,
        C::Stamp(StampCommand::Reset {
            target: "prerelease".to_string(),
        }),
    )
    .unwrap();
    assert_eq!(
        edits(&world),
        [ConfigEdit::Remove {
            path: key(&["stamp", "prerelease"])
        }]
    );
}

#[test]
fn test_dirty_counts_is_all_or_tracked() {
    let world = World::new();
    run(&world, C::Dirty(DirtyCommand::Set("tracked".to_string()))).unwrap();
    assert_eq!(
        edits(&world),
        [ConfigEdit::Set {
            path: key(&["dirty", "counts"]),
            value: text("tracked")
        }]
    );
    assert!(run(&world, C::Dirty(DirtyCommand::Set("none".to_string()))).is_err());
    assert_eq!(
        run(&world, C::Dirty(DirtyCommand::Status)).unwrap().lines,
        ["dirty.counts: all"]
    );
}

#[test]
fn test_release_branch_and_templates_are_set_by_their_words() {
    let world = World::new();
    run(
        &world,
        C::Release(ReleaseCommand::Branch("none".to_string())),
    )
    .unwrap();
    run(
        &world,
        C::Release(ReleaseCommand::Set {
            key: "tag-template".to_string(),
            value: "t".to_string(),
        }),
    )
    .unwrap();
    assert_eq!(
        edits(&world),
        [
            ConfigEdit::Set {
                path: key(&["release", "branch"]),
                value: text("none")
            },
            ConfigEdit::Set {
                path: key(&["release", "tagTemplate"]),
                value: text("t")
            },
        ]
    );
    assert!(run(
        &world,
        C::Release(ReleaseCommand::Branch("maybe".to_string()))
    )
    .is_err());
    assert!(run(
        &world,
        C::Release(ReleaseCommand::Set {
            key: "x".to_string(),
            value: "t".to_string()
        })
    )
    .is_err());
    let lines = run(&world, C::Release(ReleaseCommand::Status))
        .unwrap()
        .lines;
    assert_eq!(lines[0], "release.branch: create");
    assert_eq!(lines.len(), 5);
}

#[test]
fn test_updates_are_listed_added_and_removed_by_number() {
    let mut world = World::new();
    world.settings.updates = vec![Update {
        file: "a.json".to_string(),
        path: "version".to_string(),
        template: "{{Major}}".to_string(),
        format: None,
    }];
    assert_eq!(
        run(&world, C::Updates(UpdatesCommand::List)).unwrap().lines,
        ["1: a.json version = {{Major}}"]
    );
    run(
        &world,
        C::Updates(UpdatesCommand::Add {
            file: "b.toml".to_string(),
            path: "package.version".to_string(),
            template: "{{MajorMinorPatch}}".to_string(),
            format: Some("toml".to_string()),
        }),
    )
    .unwrap();
    let [ConfigEdit::Set {
        path,
        value: ConfigValue::List(all),
    }] = &edits(&world)[..]
    else {
        panic!()
    };
    assert_eq!(path, &key(&["updates"]));
    assert_eq!(all.len(), 2);
    run(&world, C::Updates(UpdatesCommand::Remove { number: 1 })).unwrap();
    assert_eq!(world.config_edits.borrow().len(), 2);
    let last = world.config_edits.borrow().last().cloned().unwrap();
    assert_eq!(
        last,
        ConfigEdit::Remove {
            path: key(&["updates"])
        }
    );
}

#[test]
fn test_an_update_in_a_format_that_is_not_known_or_a_number_out_of_range_is_refused() {
    let world = World::new();
    let bad = C::Updates(UpdatesCommand::Add {
        file: "a".to_string(),
        path: "p".to_string(),
        template: "t".to_string(),
        format: Some("xml".to_string()),
    });
    assert!(matches!(
        run(&world, bad),
        Err(Error::InvalidArgument { name: "format", .. })
    ));
    assert!(run(&world, C::Updates(UpdatesCommand::Remove { number: 1 })).is_err());
}

#[test]
fn test_the_configuration_is_beside_version_or_in_the_working_directory() {
    let mut world = World::new();
    world.version_path = Some("/repo/tools/VERSION".into());
    let done = world
        .app("/repo/tools/src")
        .config(Options::default(), &C::Prefix(PrefixCommand::Enable))
        .unwrap();
    assert_eq!(done.wrote, [PathBuf::from("/repo/tools/.versionator.yaml")]);
    let mut bare = World::new();
    bare.version_path = None;
    let done = bare
        .app("/work")
        .config(Options::default(), &C::Prefix(PrefixCommand::Enable))
        .unwrap();
    assert_eq!(done.wrote, [PathBuf::from("/work/.versionator.yaml")]);
}

#[test]
fn test_removing_a_rule_keeps_the_others_in_order_and_the_last_number_is_valid() {
    let mut world = World::new();
    world.settings.template = Template::from_rules(vec![
        Rule::new(vec![], Target::Metadata, "a"),
        Rule::new(vec![], Target::Metadata, "b"),
        Rule::new(vec![], Target::Metadata, "c"),
    ])
    .unwrap();
    let values = |world: &World| -> Vec<String> {
        let edits = world.config_edits.borrow();
        let Some(ConfigEdit::Set {
            value: ConfigValue::List(rules),
            ..
        }) = edits.last()
        else {
            panic!()
        };
        rules
            .iter()
            .map(|rule| {
                let ConfigValue::Map(entries) = rule else {
                    panic!()
                };
                let (_, ConfigValue::Text(value)) =
                    entries.iter().find(|(k, _)| k == "value").unwrap()
                else {
                    panic!()
                };
                value.clone()
            })
            .collect()
    };
    run(
        &world,
        C::Stamp(StampCommand::Remove {
            target: "metadata".to_string(),
            number: 2,
        }),
    )
    .unwrap();
    assert_eq!(values(&world), ["a", "c"]);
    run(
        &world,
        C::Stamp(StampCommand::Remove {
            target: "metadata".to_string(),
            number: 3,
        }),
    )
    .unwrap();
    assert_eq!(values(&world), ["a", "b"]);
    run(
        &world,
        C::Stamp(StampCommand::Remove {
            target: "metadata".to_string(),
            number: 1,
        }),
    )
    .unwrap();
    assert_eq!(values(&world), ["b", "c"]);
}
