//! `support schema`: the commands, flags and template variables, described
//! for tools and for the documentation generator.

use clap::{Arg, Command};
use serde_json::{json, Map, Value};
use versionator_emit::{variables, Facts, Inputs};
use versionator_stamp::{HashLengths, UtcDateTime};
use versionator_version::Version;

/// The program's whole description.
pub fn describe(root: &Command, version: &str) -> Value {
    let globals: Vec<Value> = root
        .get_arguments()
        .filter(|arg| arg.is_global_set() || arg.get_long().is_some())
        .filter(|arg| arg.get_id() != "help" && arg.get_id() != "version")
        .map(flag)
        .collect();
    json!({
        "name": root.get_name(),
        "version": version,
        "description": root.get_about().map(ToString::to_string).unwrap_or_default(),
        "globalFlags": globals,
        "commands": root.get_subcommands().map(command).collect::<Vec<_>>(),
        "templateVariables": template_variables(),
    })
}

fn flag(arg: &Arg) -> Value {
    let takes_value = arg.get_action().takes_values();
    let default = arg
        .get_default_values()
        .iter()
        .map(|value| value.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(",");
    json!({
        "name": arg.get_long().unwrap_or_else(|| arg.get_id().as_str()),
        "shorthand": arg.get_short().map(|c| c.to_string()).unwrap_or_default(),
        "type": if takes_value { "string" } else { "bool" },
        "default": default,
        "description": arg.get_help().map(ToString::to_string).unwrap_or_default(),
    })
}

fn positional(arg: &Arg) -> Value {
    let values: Vec<Value> = arg
        .get_possible_values()
        .iter()
        .map(|value| {
            json!({
                "name": value.get_name(),
                "description": value.get_help().map(ToString::to_string).unwrap_or_default(),
            })
        })
        .collect();
    json!({
        "name": arg.get_id().as_str(),
        "required": arg.is_required_set(),
        "description": arg.get_help().map(ToString::to_string).unwrap_or_default(),
        "values": values,
    })
}

fn command(command: &Command) -> Value {
    let mut entry = Map::new();
    entry.insert("name".into(), json!(command.get_name()));
    entry.insert(
        "short".into(),
        json!(command
            .get_about()
            .map(ToString::to_string)
            .unwrap_or_default()),
    );
    entry.insert(
        "long".into(),
        json!(command
            .get_after_help()
            .map(ToString::to_string)
            .unwrap_or_default()),
    );
    let own =
        |arg: &&Arg| !arg.is_global_set() && arg.get_id() != "help" && arg.get_id() != "version";
    let flags: Vec<Value> = command
        .get_arguments()
        .filter(own)
        .filter(|arg| arg.get_long().is_some())
        .map(flag)
        .collect();
    let args: Vec<Value> = command
        .get_arguments()
        .filter(own)
        .filter(|arg| arg.get_long().is_none() && arg.get_short().is_none())
        .map(positional)
        .collect();
    entry.insert("flags".into(), json!(flags));
    entry.insert("args".into(), json!(args));
    entry.insert(
        "subcommands".into(),
        json!(command
            .get_subcommands()
            .map(self::command)
            .collect::<Vec<_>>()),
    );
    Value::Object(entry)
}

/// The template variables, as a template sees them, grouped by what they
/// describe.
fn template_variables() -> Value {
    let version = Version::new(0, 0, 0);
    let moment = UtcDateTime::new(2000, 1, 1, 0, 0, 0).expect("a date");
    let facts = Facts {
        hash: String::new(),
        branch: String::new(),
        commits_since_tag: Some(0),
        uncommitted_changes: 0,
        version_source_hash: String::new(),
        commit_author: String::new(),
        commit_author_email: String::new(),
        commit_date: Some(moment),
        on_tag: false,
        tag_name: String::new(),
    };
    let inputs = Inputs {
        version: &version,
        prefix: "",
        prerelease: None,
        metadata: None,
        facts: Some(&facts),
        build: moment,
        hash_lengths: HashLengths::default(),
        custom: &[],
    };
    let mut groups: [(&str, Vec<String>); 4] = [
        ("versionComponents", vec![]),
        ("vcs", vec![]),
        ("commit", vec![]),
        ("build", vec![]),
    ];
    for (name, _) in variables(&inputs).entries() {
        let group = if name.starts_with("commit.") {
            2
        } else if name.starts_with("build.")
            && name != "build_number"
            && name != "build_number_padded"
        {
            3
        } else if is_version_part(&name) {
            0
        } else {
            1
        };
        groups[group].1.push(name);
    }
    Value::Object(
        groups
            .into_iter()
            .map(|(group, names)| {
                let entries: Vec<Value> = names
                    .into_iter()
                    .map(|name| json!({ "name": name }))
                    .collect();
                (group.to_string(), Value::Array(entries))
            })
            .collect(),
    )
}

fn is_version_part(name: &str) -> bool {
    matches!(
        name,
        "major" | "minor" | "patch" | "revision" | "major_minor" | "major_minor_patch" | "prefix"
    ) || name.starts_with("prerelease")
        || name.starts_with("metadata")
}

#[cfg(test)]
#[path = "schema.test.rs"]
mod tests;
