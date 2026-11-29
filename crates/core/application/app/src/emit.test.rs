use std::path::PathBuf;

use versionator_emit::Format;

use super::*;
use crate::fakes::World;

fn format(format: Format) -> EmitRequest {
    EmitRequest {
        format: Some(format),
        ..EmitRequest::default()
    }
}

#[test]
fn test_a_format_is_rendered_from_its_template() {
    let world = World::new();
    let emitted = world
        .app("/repo")
        .emit(Options::default(), &format(Format::Python))
        .unwrap();
    assert!(
        emitted.text.contains("__version__ = \"1.2.3\""),
        "{}",
        emitted.text
    );
    assert!(emitted.text.contains("__version_tuple__ = (1, 2, 3)"));
    assert_eq!(emitted.written, None);
    assert!(emitted.warnings.is_empty(), "the templates use no old name");
}

#[test]
fn test_a_template_wins_over_a_format_and_a_file() {
    let world = World::new();
    world.file("/repo/t.tmpl", "from a file");
    let request = EmitRequest {
        format: Some(Format::Python),
        template: Some("v{{major}}.{{minor}}.{{patch}}".to_string()),
        template_file: Some("t.tmpl".into()),
        ..EmitRequest::default()
    };
    assert_eq!(
        world
            .app("/repo")
            .emit(Options::default(), &request)
            .unwrap()
            .text,
        "v1.2.3"
    );
}

#[test]
fn test_a_template_file_is_read_from_the_working_directory() {
    let world = World::new();
    world.file("/repo/sub/custom.tmpl", "Version: {{major_minor_patch}}");
    let request = EmitRequest {
        template_file: Some("custom.tmpl".into()),
        ..EmitRequest::default()
    };
    assert_eq!(
        world
            .app("/repo/sub")
            .emit(Options::default(), &request)
            .unwrap()
            .text,
        "Version: 1.2.3"
    );
}

#[test]
fn test_a_template_file_that_is_not_there_is_the_ports_failure() {
    let world = World::new();
    let request = EmitRequest {
        template_file: Some("nonexistent.tmpl".into()),
        ..EmitRequest::default()
    };
    assert!(matches!(
        world.app("/repo").emit(Options::default(), &request),
        Err(Error::Port(_))
    ));
}

#[test]
fn test_nothing_to_emit_is_an_error() {
    let world = World::new();
    let error = world
        .app("/repo")
        .emit(Options::default(), &EmitRequest::default())
        .unwrap_err();
    assert_eq!(error, Error::EmitNeedsAFormat);
}

#[test]
fn test_an_output_file_gets_the_text_and_nothing_is_printed() {
    let world = World::new();
    let request = EmitRequest {
        output: Some("pkg/_version.py".into()),
        ..format(Format::Python)
    };
    let emitted = world
        .app("/repo")
        .emit(Options::default(), &request)
        .unwrap();
    assert_eq!(emitted.text, "");
    assert_eq!(
        emitted.written,
        Some(PathBuf::from("/repo/pkg/_version.py"))
    );
    let written = world
        .files
        .borrow()
        .get(&PathBuf::from("/repo/pkg/_version.py"))
        .cloned()
        .unwrap();
    assert!(written.contains("__version__ = \"1.2.3\""));
}

#[test]
fn test_set_values_are_template_variables() {
    let world = World::new();
    let request = EmitRequest {
        template: Some("{{Env}}-{{major}}".to_string()),
        set: vec![("Env".to_string(), "prod".to_string())],
        ..EmitRequest::default()
    };
    assert_eq!(
        world
            .app("/repo")
            .emit(Options::default(), &request)
            .unwrap()
            .text,
        "prod-1"
    );
}

#[test]
fn test_a_user_template_with_an_old_name_warns() {
    let world = World::new();
    let request = EmitRequest {
        template: Some("{{Major}}".to_string()),
        ..EmitRequest::default()
    };
    let emitted = world
        .app("/repo")
        .emit(Options::default(), &request)
        .unwrap();
    assert_eq!(emitted.text, "1");
    assert_eq!(emitted.warnings.len(), 1);
}

#[test]
fn test_the_template_is_checked_before_the_repository_is_asked() {
    let mut world = World::new();
    world.version_path = None;
    let request = EmitRequest {
        template: Some("{{open".to_string()),
        ..EmitRequest::default()
    };
    assert!(matches!(
        world.app("/repo").emit(Options::default(), &request),
        Err(Error::Emit(_))
    ));
}

#[test]
fn test_dump_is_the_template_as_it_is_and_needs_no_repository() {
    let mut world = World::new();
    world.version_path = None;
    let dumped = world.app("/repo").dump(Format::Python, None).unwrap();
    assert!(dumped.text.contains("{{major_minor_patch}}"));
    assert_eq!(dumped.written, None);
}

#[test]
fn test_dump_to_a_file() {
    let world = World::new();
    let path = PathBuf::from("_version.tmpl.py");
    let dumped = world
        .app("/repo")
        .dump(Format::Python, Some(&path))
        .unwrap();
    assert_eq!(dumped.text, "");
    assert_eq!(
        dumped.written,
        Some(PathBuf::from("/repo/_version.tmpl.py"))
    );
    assert!(
        world.files.borrow()[&PathBuf::from("/repo/_version.tmpl.py")]
            .contains("{{major_minor_patch}}")
    );
}
