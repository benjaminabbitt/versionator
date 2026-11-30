use super::*;
use crate::command;

fn schema() -> Value {
    describe(&command("1.2.3"), "1.2.3")
}

fn names(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["name"].as_str().unwrap())
        .collect()
}

#[test]
fn test_the_schema_names_the_program_its_version_and_its_commands() {
    let schema = schema();
    assert_eq!(schema["name"], "versionator");
    assert_eq!(schema["version"], "1.2.3");
    let top = names(&schema["commands"]);
    for expected in [
        "output", "config", "set", "bump", "release", "init", "support",
    ] {
        assert!(top.contains(&expected), "{expected} in {top:?}");
    }
}

#[test]
fn test_commands_nest_their_subcommands() {
    let schema = schema();
    let output = schema["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "output")
        .unwrap();
    assert!(names(&output["subcommands"]).contains(&"version"));
}

#[test]
fn test_a_positional_lists_the_values_it_takes() {
    let schema = schema();
    let bump = schema["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "bump")
        .unwrap();
    let direction = bump["args"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["name"] == "direction")
        .unwrap();
    assert_eq!(names(&direction["values"]), ["increment", "decrement"]);
}

#[test]
fn test_flags_say_their_type_and_default() {
    let schema = schema();
    let bump = schema["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "bump")
        .unwrap();
    let mode = bump["flags"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["name"] == "mode")
        .unwrap();
    assert_eq!(mode["type"], "string");
    assert_eq!(mode["default"], "all");
    let dry = bump["flags"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["name"] == "dry-run")
        .unwrap();
    assert_eq!(dry["type"], "bool");
}

#[test]
fn test_the_global_flags_are_listed_and_not_repeated_on_commands() {
    let schema = schema();
    let globals = names(&schema["globalFlags"]);
    assert!(
        globals.contains(&"format") && globals.contains(&"detailed-exitcode"),
        "{globals:?}"
    );
    let set = schema["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "set")
        .unwrap();
    assert!(!names(&set["flags"]).contains(&"format"));
}

#[test]
fn test_the_template_variables_are_grouped_by_what_they_describe() {
    let schema = schema();
    let vars = &schema["templateVariables"];
    assert!(names(&vars["versionComponents"]).contains(&"major"));
    assert!(names(&vars["versionComponents"]).contains(&"prerelease_with_dash"));
    assert!(names(&vars["vcs"]).contains(&"short_hash"));
    assert!(names(&vars["vcs"]).contains(&"build_number"));
    assert!(names(&vars["commit"]).contains(&"commit.author"));
    assert!(names(&vars["build"]).contains(&"build.year"));
}
