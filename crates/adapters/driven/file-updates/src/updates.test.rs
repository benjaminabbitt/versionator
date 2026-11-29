use std::path::Path;

use coded_diagnostic::Diagnostic;
use file_system::{Fs, Perms, Rooted};
use os::Mode;

use super::*;

fn project(files: &[(&str, &str)]) -> Rooted {
    let fs = Rooted::temp().unwrap();
    for (name, text) in files {
        fs.write_atomic(
            Path::new(&format!("/{name}")),
            text.as_bytes(),
            Perms::KeepOr(Mode::FILE),
        )
        .unwrap();
    }
    fs
}

fn request(file: &str, path: &str, value: &str) -> UpdateRequest {
    UpdateRequest {
        file: Path::new("/").join(file),
        path: path.to_string(),
        format: None,
        value: value.to_string(),
    }
}

fn plan(fs: &Rooted, requests: &[UpdateRequest]) -> PortResult<Vec<Rewrite>> {
    FileEdits::new(fs).plan(requests)
}

#[test]
fn test_a_json_field_is_replaced_and_the_rest_of_the_text_kept() {
    let fs = project(&[(
        "package.json",
        "{\n  \"name\": \"x\",\n  \"version\": \"0.0.1\" ,\n  \"z\": [1,2]\n}\n",
    )]);
    let rewrites = plan(&fs, &[request("package.json", "version", "1.0.0")]).unwrap();
    assert_eq!(
        rewrites[0].after,
        "{\n  \"name\": \"x\",\n  \"version\": \"1.0.0\" ,\n  \"z\": [1,2]\n}\n"
    );
}

#[test]
fn test_a_toml_field_keeps_its_comment_and_its_neighbours() {
    let text = "[workspace.dependencies]\ncore-lib = { path = \"c\", version = \"1.0.0\" }\n[workspace.package]\nversion = \"1.0.0\" # stamped\n";
    let fs = project(&[("Cargo.toml", text)]);
    let rewrites = plan(
        &fs,
        &[request(
            "Cargo.toml",
            "workspace.package.version",
            "0.7.0-pre1",
        )],
    )
    .unwrap();
    assert_eq!(
        rewrites[0].after,
        "[workspace.dependencies]\ncore-lib = { path = \"c\", version = \"1.0.0\" }\n[workspace.package]\nversion = \"0.7.0-pre1\" # stamped\n"
    );
}

#[test]
fn test_a_yaml_field_keeps_its_comments_and_its_layout() {
    let text = "# chart\napiVersion: v2\nname: app # name\nversion: 0.0.1\nappVersion: 0.0.1\n";
    let fs = project(&[("Chart.yaml", text)]);
    let rewrites = plan(
        &fs,
        &[
            request("Chart.yaml", "version", "1.0.0"),
            request("Chart.yaml", "appVersion", "1.0.0"),
        ],
    )
    .unwrap();
    assert_eq!(rewrites.len(), 1, "one rewrite however many fields");
    assert_eq!(
        rewrites[0].after,
        "# chart\napiVersion: v2\nname: app # name\nversion: 1.0.0\nappVersion: 1.0.0\n"
    );
}

#[test]
fn test_updates_to_different_files_are_different_rewrites_in_order() {
    let fs = project(&[
        ("a.json", "{\"version\": \"0\"}"),
        ("b.yaml", "version: 0\n"),
    ]);
    let rewrites = plan(
        &fs,
        &[
            request("a.json", "version", "1"),
            request("b.yaml", "version", "1"),
        ],
    )
    .unwrap();
    assert_eq!(rewrites.len(), 2);
    assert!(rewrites[0].file.ends_with("a.json"));
    assert!(rewrites[1].file.ends_with("b.yaml"));
}

#[test]
fn test_the_format_is_the_updates_when_it_says_and_the_extension_otherwise() {
    let fs = project(&[("manifest", "{\"version\": \"0\"}")]);
    let mut update = request("manifest", "version", "1");
    assert_eq!(
        plan(&fs, &[update.clone()]).unwrap_err().cause.code(),
        "versionator-file-updates-unknown-format"
    );
    update.format = Some("json".to_string());
    assert!(plan(&fs, &[update]).is_ok());
}

#[test]
fn test_a_missing_file_is_a_refusal_naming_it() {
    let fs = project(&[]);
    let error = plan(&fs, &[request("nonexistent.json", "version", "1")]).unwrap_err();
    assert!(error.declined);
    assert_eq!(
        error.cause.code(),
        "versionator-file-updates-file-not-found"
    );
}

#[test]
fn test_a_missing_path_is_a_refusal_naming_path_and_file() {
    let fs = project(&[("Cargo.toml", "[package]\nname = \"app\"\n")]);
    let error = plan(&fs, &[request("Cargo.toml", "package.version", "1.2.3")]).unwrap_err();
    assert_eq!(
        error.cause.code(),
        "versionator-file-updates-path-not-found"
    );
    assert!(error.cause.to_string().contains("package.version"));
}

#[test]
fn test_a_four_part_version_is_refused_for_cargo_toml_only() {
    let fs = project(&[
        ("Cargo.toml", "[package]\nversion = \"1.0.0\"\n"),
        ("other.toml", "[package]\nversion = \"1.0.0\"\n"),
    ]);
    let error = plan(&fs, &[request("Cargo.toml", "package.version", "1.2.3.4")]).unwrap_err();
    assert_eq!(
        error.cause.code(),
        "versionator-file-updates-bad-cargo-version"
    );
    assert!(plan(&fs, &[request("other.toml", "package.version", "1.2.3.4")]).is_ok());
}

#[test]
fn test_one_bad_update_stops_the_whole_plan() {
    let fs = project(&[("a.json", "{\"version\": \"0\"}")]);
    let error = plan(
        &fs,
        &[
            request("a.json", "version", "1"),
            request("gone.json", "version", "1"),
        ],
    )
    .unwrap_err();
    assert_eq!(
        error.cause.code(),
        "versionator-file-updates-file-not-found"
    );
}

#[test]
fn test_a_file_that_is_not_its_format_is_a_failure() {
    let fs = project(&[("a.json", "{ not json")]);
    let error = plan(&fs, &[request("a.json", "version", "1")]).unwrap_err();
    assert!(!error.declined);
    assert_eq!(error.cause.code(), "versionator-file-updates-unreadable");
}

#[test]
fn test_a_path_that_is_not_a_path_is_refused() {
    let fs = project(&[("a.json", "{}")]);
    let error = plan(&fs, &[request("a.json", "a[", "1")]).unwrap_err();
    assert_eq!(error.cause.code(), "versionator-file-updates-bad-path");
}

#[test]
fn test_planning_writes_nothing() {
    let fs = project(&[("a.json", "{\"version\": \"0\"}")]);
    plan(&fs, &[request("a.json", "version", "1")]).unwrap();
    assert_eq!(
        fs.read_to_string(Path::new("/a.json")).unwrap(),
        "{\"version\": \"0\"}"
    );
}
