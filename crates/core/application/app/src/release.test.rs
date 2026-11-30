use std::path::PathBuf;

use versionator_ports::Update;

use crate::fakes::{World, HASH};
use crate::{Error, Options, ReleaseRequest};

/// VERSION 1.3.0 past the tag v1.2.3, and VERSION itself changed.
fn ready() -> World {
    let mut world = World::new();
    world.version_text = "1.3.0\n".to_string();
    world.changes = vec![PathBuf::from("/repo/VERSION")];
    world
}

fn release(world: &World, request: &ReleaseRequest) -> Result<crate::Released, Error> {
    world.app("/repo").release(Options::default(), request)
}

fn calls(world: &World) -> Vec<String> {
    world.calls.borrow().clone()
}

#[test]
fn test_a_release_commits_the_version_tags_it_and_makes_the_branch_in_that_order() {
    let world = ready();
    let released = release(&world, &ReleaseRequest::default()).unwrap();
    assert_eq!(released.tag, "v1.3.0");
    assert_eq!(released.branch.as_deref(), Some("release/v1.3.0"));
    assert_eq!(
        calls(&world),
        [
            "commit /repo/VERSION chore(release): v1.3.0",
            "tag v1.3.0 Release 1.3.0 force=false",
            "branch release/v1.3.0 force=false",
        ]
    );
    assert_eq!(released.committed, [PathBuf::from("/repo/VERSION")]);
    assert!(!released.already);
}

#[test]
fn test_a_version_already_committed_is_not_committed_again() {
    let mut world = ready();
    world.changes = vec![];
    release(&world, &ReleaseRequest::default()).unwrap();
    assert!(!calls(&world).iter().any(|c| c.starts_with("commit")));
}

#[test]
fn test_the_message_is_the_one_asked_for_or_the_configured_template() {
    let world = ready();
    let request = ReleaseRequest {
        message: Some("Release version".to_string()),
        ..ReleaseRequest::default()
    };
    release(&world, &request).unwrap();
    assert!(calls(&world).contains(&"tag v1.3.0 Release version force=false".to_string()));
    let mut metadata = ready();
    metadata.version_text = "1.3.0+build.123\n".to_string();
    release(&metadata, &ReleaseRequest::default()).unwrap();
    assert!(
        calls(&metadata).contains(&"tag v1.3.0 Release 1.3.0+build.123 force=false".to_string())
    );
}

#[test]
fn test_no_branch_or_a_configuration_of_none_makes_no_branch() {
    let world = ready();
    let request = ReleaseRequest {
        no_branch: true,
        ..ReleaseRequest::default()
    };
    assert_eq!(release(&world, &request).unwrap().branch, None);
    let mut none = ready();
    none.settings.release.branch = false;
    assert_eq!(
        release(&none, &ReleaseRequest::default()).unwrap().branch,
        None
    );
    assert!(!calls(&none).iter().any(|c| c.starts_with("branch")));
}

#[test]
fn test_the_templates_name_the_tag_the_branch_and_the_message() {
    let mut world = ready();
    world.settings.release.tag_template = "tools-{{Prefix}}{{MajorMinorPatch}}".to_string();
    world.settings.release.branch_template = "releases/{{MajorMinor}}".to_string();
    world.settings.release.message_template = "chore(release): {{Tag}}".to_string();
    let released = release(&world, &ReleaseRequest::default()).unwrap();
    assert_eq!(released.tag, "tools-v1.3.0");
    assert_eq!(released.branch.as_deref(), Some("releases/1.3"));
    assert!(calls(&world)
        .contains(&"tag tools-v1.3.0 chore(release): tools-v1.3.0 force=false".to_string()));
}

#[test]
fn test_the_module_path_is_the_projects_directory_below_the_root() {
    let mut world = ready();
    world.version_path = Some("/repo/tools/VERSION".into());
    world.changes = vec![PathBuf::from("/repo/tools/VERSION")];
    world.settings.release.tag_template = "{{ModulePath}}{{Prefix}}{{MajorMinorPatch}}".to_string();
    world.settings.release.message_template = "{{ModuleName}}".to_string();
    let released = world
        .app("/repo/tools")
        .release(Options::default(), &ReleaseRequest::default())
        .unwrap();
    assert_eq!(released.tag, "tools/v1.3.0");
    assert!(calls(&world).contains(&"tag tools/v1.3.0 tools force=false".to_string()));
}

#[test]
fn test_a_name_git_refuses_is_refused_before_anything_is_written() {
    let mut world = ready();
    world.settings.release.tag_template = "release {{MajorMinorPatch}}".to_string();
    let error = release(&world, &ReleaseRequest::default()).unwrap_err();
    assert!(matches!(error, Error::InvalidName { kind: "tag", .. }));
    assert_eq!(calls(&world), Vec::<String>::new());
    let mut branch = ready();
    branch.settings.release.branch_prefix = "my release/".to_string();
    assert!(matches!(
        release(&branch, &ReleaseRequest::default()),
        Err(Error::InvalidName { kind: "branch", .. })
    ));
}

#[test]
fn test_a_version_not_past_the_latest_tag_is_refused() {
    let mut world = World::new();
    world.version_text = "1.2.0\n".to_string();
    let error = release(&world, &ReleaseRequest::default()).unwrap_err();
    assert!(matches!(error, Error::BehindTag { .. }));
    let equal = World::new();
    assert!(matches!(
        release(&equal, &ReleaseRequest::default()),
        Err(Error::BehindTag { .. })
    ));
    equal
        .tags
        .borrow_mut()
        .insert("v1.2.3".to_string(), HASH.to_string());
    assert!(release(&equal, &ReleaseRequest::default()).unwrap().already);
}

#[test]
fn test_releasing_the_commit_that_is_tagged_makes_nothing_and_succeeds() {
    let world = World::new();
    world
        .tags
        .borrow_mut()
        .insert("v1.2.3".to_string(), HASH.to_string());
    world
        .branches
        .borrow_mut()
        .insert("release/v1.2.3".to_string(), HASH.to_string());
    let released = release(&world, &ReleaseRequest::default()).unwrap();
    assert!(released.already);
    assert_eq!(calls(&world), Vec::<String>::new());
}

#[test]
fn test_a_tag_on_another_commit_is_refused_unless_forced() {
    let world = World::new();
    world
        .tags
        .borrow_mut()
        .insert("v1.2.3".to_string(), "other".to_string());
    let error = release(&world, &ReleaseRequest::default()).unwrap_err();
    assert!(matches!(error, Error::TagExists { .. }));
    assert_eq!(calls(&world), Vec::<String>::new());
    let forced = ReleaseRequest {
        force: true,
        ..ReleaseRequest::default()
    };
    release(&world, &forced).unwrap();
    assert!(calls(&world).contains(&"tag v1.2.3 Release 1.2.3 force=true".to_string()));
}

#[test]
fn test_a_branch_on_another_commit_is_refused_unless_forced() {
    let world = ready();
    world
        .branches
        .borrow_mut()
        .insert("release/v1.3.0".to_string(), "other".to_string());
    assert!(matches!(
        release(&world, &ReleaseRequest::default()),
        Err(Error::BranchExists { .. })
    ));
    assert_eq!(calls(&world), Vec::<String>::new());
    let forced = ReleaseRequest {
        force: true,
        ..ReleaseRequest::default()
    };
    release(&world, &forced).unwrap();
    assert!(calls(&world).contains(&"branch release/v1.3.0 force=true".to_string()));
}

#[test]
fn test_a_tree_with_other_changes_is_refused_naming_them() {
    let mut world = ready();
    world.changes.push(PathBuf::from("/repo/dirty.txt"));
    let error = release(&world, &ReleaseRequest::default()).unwrap_err();
    assert_eq!(
        error,
        Error::Dirty {
            files: "dirty.txt".to_string()
        }
    );
    assert_eq!(calls(&world), Vec::<String>::new());
}

#[test]
fn test_the_configuration_and_the_files_of_the_updates_do_not_make_the_tree_dirty() {
    let mut world = ready();
    world.settings.updates = vec![Update {
        file: "package.json".to_string(),
        path: "version".to_string(),
        template: "{{MajorMinorPatch}}".to_string(),
        format: None,
    }];
    world.file("/repo/package.json", "old");
    world.changes.push(PathBuf::from("/repo/.versionator.yaml"));
    world.changes.push(PathBuf::from("/repo/package.json"));
    release(&world, &ReleaseRequest::default()).unwrap();
}

#[test]
fn test_the_updates_are_written_and_committed_with_the_version() {
    let mut world = ready();
    world.settings.updates = vec![Update {
        file: "package.json".to_string(),
        path: "version".to_string(),
        template: "{{MajorMinorPatch}}".to_string(),
        format: None,
    }];
    world.file("/repo/package.json", "old");
    let released = release(&world, &ReleaseRequest::default()).unwrap();
    assert_eq!(released.updated, 1);
    assert_eq!(
        released.committed,
        [
            PathBuf::from("/repo/package.json"),
            PathBuf::from("/repo/VERSION")
        ]
    );
    assert_eq!(
        world.files.borrow()[&PathBuf::from("/repo/package.json")],
        "version=1.3.0"
    );
}

#[test]
fn test_an_update_that_cannot_be_made_stops_the_release_before_a_write() {
    let mut world = ready();
    world.settings.updates = vec![Update {
        file: "gone.json".to_string(),
        path: "version".to_string(),
        template: "{{MajorMinorPatch}}".to_string(),
        format: None,
    }];
    assert!(matches!(
        release(&world, &ReleaseRequest::default()),
        Err(Error::Port(_))
    ));
    assert_eq!(calls(&world), Vec::<String>::new());
}

#[test]
fn test_outside_a_repository_there_is_nothing_to_release() {
    let mut world = ready();
    world.snapshot = None;
    world.root = None;
    assert!(matches!(
        release(&world, &ReleaseRequest::default()),
        Err(Error::NotARepository { .. })
    ));
}

#[test]
fn test_push_sends_the_tag_and_the_branch_in_one_push() {
    let world = ready();
    let request = ReleaseRequest {
        push: Some("origin".to_string()),
        ..ReleaseRequest::default()
    };
    let released = release(&world, &request).unwrap();
    assert_eq!(released.pushed_to.as_deref(), Some("origin"));
    assert_eq!(
        calls(&world).last().unwrap(),
        "push origin [\"v1.3.0\"] [\"release/v1.3.0\"] force=false"
    );
}

#[test]
fn test_a_refused_push_takes_back_the_tag_and_the_branch_this_run_made() {
    let mut world = ready();
    world.push_fails = true;
    let request = ReleaseRequest {
        push: Some("origin".to_string()),
        ..ReleaseRequest::default()
    };
    assert!(release(&world, &request).is_err());
    assert_eq!(
        calls(&world).last().unwrap(),
        "delete [\"v1.3.0\"] [\"release/v1.3.0\"]"
    );
    assert!(world.tags.borrow().is_empty());
}

#[test]
fn test_a_refused_push_leaves_a_tag_that_was_there_before() {
    let mut world = World::new();
    world.push_fails = true;
    world
        .tags
        .borrow_mut()
        .insert("v1.2.3".to_string(), HASH.to_string());
    let request = ReleaseRequest {
        push: Some("origin".to_string()),
        no_branch: true,
        ..ReleaseRequest::default()
    };
    assert!(release(&world, &request).is_err());
    assert!(world.tags.borrow().contains_key("v1.2.3"));
}

#[test]
fn test_where_no_prefix_is_configured_a_tag_still_starts_with_v_and_an_empty_one_does_not() {
    let mut world = ready();
    world.settings.prefix = None;
    assert_eq!(
        release(&world, &ReleaseRequest::default()).unwrap().tag,
        "v1.3.0"
    );
    let mut empty = ready();
    empty.settings.prefix = Some(String::new());
    assert_eq!(
        release(&empty, &ReleaseRequest::default()).unwrap().tag,
        "1.3.0"
    );
}

#[test]
fn test_the_update_files_the_tree_changed_are_committed_with_version() {
    let mut world = World::new();
    world.version_text = "1.3.0\n".to_string();
    world.settings.updates = vec![Update {
        file: "package.json".to_string(),
        path: "version".to_string(),
        template: "{{MajorMinorPatch}}".to_string(),
        format: None,
    }];
    world.file("/repo/package.json", "version=1.3.0");
    world.changes = vec![
        PathBuf::from("/repo/VERSION"),
        PathBuf::from("/repo/package.json"),
    ];
    let released = release(&world, &ReleaseRequest::default()).unwrap();
    assert_eq!(released.updated, 0, "the file already says it");
    assert_eq!(
        released.committed,
        [
            PathBuf::from("/repo/package.json"),
            PathBuf::from("/repo/VERSION")
        ]
    );
}

#[test]
fn test_a_refused_push_leaves_a_branch_that_was_there_before() {
    let mut world = ready();
    world.push_fails = true;
    world
        .branches
        .borrow_mut()
        .insert("release/v1.3.0".to_string(), "other".to_string());
    let request = ReleaseRequest {
        push: Some("origin".to_string()),
        force: true,
        ..ReleaseRequest::default()
    };
    assert!(release(&world, &request).is_err());
    assert!(world.branches.borrow().contains_key("release/v1.3.0"));
    assert!(!world.tags.borrow().contains_key("v1.3.0") || world.tags.borrow().is_empty());
}

#[test]
fn test_a_branch_at_head_is_refused_when_the_release_will_move_head() {
    let world = ready();
    world
        .branches
        .borrow_mut()
        .insert("release/v1.3.0".to_string(), HASH.to_string());
    assert!(matches!(
        release(&world, &ReleaseRequest::default()),
        Err(Error::BranchExists { .. })
    ));
}

#[test]
fn test_a_branch_on_another_commit_is_refused_even_when_nothing_is_committed() {
    let mut world = ready();
    world.changes = vec![];
    world
        .branches
        .borrow_mut()
        .insert("release/v1.3.0".to_string(), "other".to_string());
    assert!(matches!(
        release(&world, &ReleaseRequest::default()),
        Err(Error::BranchExists { .. })
    ));
}

#[test]
fn test_a_tag_that_was_moved_is_not_deleted_when_the_push_is_refused() {
    let mut world = World::new();
    world.push_fails = true;
    world
        .tags
        .borrow_mut()
        .insert("v1.2.3".to_string(), "other".to_string());
    let request = ReleaseRequest {
        push: Some("origin".to_string()),
        force: true,
        no_branch: true,
        ..ReleaseRequest::default()
    };
    assert!(release(&world, &request).is_err());
    assert!(
        world.tags.borrow().contains_key("v1.2.3"),
        "it was there before this run"
    );
}

#[test]
fn test_a_release_on_the_built_in_templates_warns_of_nothing() {
    let world = ready();
    let released = release(&world, &ReleaseRequest::default()).unwrap();
    assert_eq!(released.warnings, []);
    assert_eq!(released.tag, "v1.3.0");
    assert_eq!(released.branch.as_deref(), Some("release/v1.3.0"));
}

#[test]
fn test_a_release_on_the_users_old_names_still_warns_once_for_each() {
    let mut world = ready();
    world.settings.release.tag_template = "{{Prefix}}{{MajorMinorPatch}}".to_string();
    world.settings.release.message_template = "Release {{MajorMinorPatch}}".to_string();
    let released = release(&world, &ReleaseRequest::default()).unwrap();
    let said: Vec<String> = released.warnings.iter().map(|w| w.to_string()).collect();
    assert!(said.iter().any(|w| w.contains("old=Prefix")), "{said:?}");
    assert!(
        said.iter().any(|w| w.contains("old=MajorMinorPatch")),
        "{said:?}"
    );
    assert_eq!(released.tag, "v1.3.0");
}

#[test]
fn test_the_releases_own_variables_answer_to_both_their_names() {
    let mut world = ready();
    world.version_path = Some("/repo/tools/VERSION".into());
    world.changes = vec![PathBuf::from("/repo/tools/VERSION")];
    world.settings.release.branch_template =
        "{{BranchPrefix}}{{Tag}}-{{module_path}}{{ModuleName}}".to_string();
    world.settings.release.message_template =
        "{{tag}} {{branch_prefix}} {{ModulePath}}|{{module_name}}".to_string();
    let released = world
        .app("/repo/tools")
        .release(Options::default(), &ReleaseRequest::default())
        .unwrap();
    assert_eq!(
        released.branch.as_deref(),
        Some("release/v1.3.0-tools/tools")
    );
    assert!(
        calls(&world).contains(&"tag v1.3.0 v1.3.0 release/ tools/|tools force=false".to_string())
    );
    assert_eq!(released.warnings, []);
}
