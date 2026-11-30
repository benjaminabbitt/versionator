use super::*;
use crate::schema::{ConfigV1, ReleaseV1, RuleV1, UpdateV1};

/// Every key of the schema-1 file, set.
fn full() -> ConfigV1 {
    let mut config = ConfigV1 {
        schema_version: 1,
        prefix: Some("v".to_string()),
        ..ConfigV1::default()
    };
    config.dirty.counts = Some("all".to_string());
    config.git.hash.short_length = Some("7".to_string());
    config.git.hash.medium_length = Some("12".to_string());
    let rule = RuleV1 {
        when: vec!["dirty".to_string()],
        value: "x".to_string(),
    };
    config.stamp.prerelease = Some(vec![rule.clone()]);
    config.stamp.metadata = Some(vec![rule]);
    config.custom.insert("A".to_string(), "b".to_string());
    config.bump.pre_1_0 = Some("strict".to_string());
    config.release = ReleaseV1 {
        branch: Some("create".to_string()),
        branch_prefix: Some("r/".to_string()),
        tag_template: Some("t".to_string()),
        branch_template: Some("b".to_string()),
        message_template: Some("m".to_string()),
    };
    config.updates = vec![UpdateV1 {
        file: "f".to_string(),
        path: "p".to_string(),
        template: "t".to_string(),
        format: Some("json".to_string()),
    }];
    config
}

fn keys(value: &serde_json::Value, path: &str, out: &mut Vec<String>) {
    if let Some(map) = value.as_object() {
        for (key, child) in map {
            let here = if path.is_empty() {
                key.clone()
            } else {
                format!("{path}.{key}")
            };
            out.push(here.clone());
            if key != "custom" {
                keys(child, &here, out);
            }
        }
    }
}

fn schema_keys(schema: &serde_json::Value, path: &str, out: &mut Vec<String>) {
    let Some(properties) = schema.get("properties").and_then(|p| p.as_object()) else {
        return;
    };
    // reprise:accept-drift: a key walk over a JSON schema in a test
    for (key, child) in properties {
        let here = if path.is_empty() {
            key.clone()
        } else {
            format!("{path}.{key}")
        };
        out.push(here.clone());
        schema_keys(child, &here, out);
    }
}

#[test]
fn test_the_schema_is_json_with_the_required_version() {
    let schema: serde_json::Value = serde_json::from_str(SCHEMA).unwrap();
    assert_eq!(schema["required"][0], "schema_version");
    assert_eq!(schema["properties"]["schema_version"]["const"], 1);
}

#[test]
fn test_the_schema_names_every_key_the_file_has_and_no_other() {
    let schema: serde_json::Value = serde_json::from_str(SCHEMA).unwrap();
    let document = serde_json::to_value(full()).unwrap();
    let mut in_file = Vec::new();
    keys(&document, "", &mut in_file);
    // Keys below a list's items are the items', named in the schema's defs.
    in_file.retain(|key| !key.starts_with("stamp.") || key.matches('.').count() == 1);
    in_file.retain(|key| !key.starts_with("updates."));
    in_file.retain(|key| !key.starts_with("custom."));
    let mut in_schema = Vec::new();
    schema_keys(&schema, "", &mut in_schema);
    in_schema.retain(|key| !key.starts_with("updates."));
    in_file.sort();
    in_schema.sort();
    assert_eq!(in_file, in_schema);
}

#[test]
fn test_serializing_a_default_file_leaves_everything_but_the_version_out() {
    let document = serde_json::to_value(ConfigV1 {
        schema_version: 1,
        ..ConfigV1::default()
    })
    .unwrap();
    assert_eq!(document, serde_json::json!({ "schema_version": 1 }));
}
