//! The configuration's two generations as the types they are read as.
//!
//! Generation 0 is the Go program's file: no schema version, camelCase keys.
//! Generation 1 is the current one, word-valued keys under a `schema_version`.
//! A file is read as the generation it declares and carried up in memory;
//! keys neither knows are ignored.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The Go program's file.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigV0 {
    pub prefix: Option<String>,
    pub metadata: MetadataV0,
    pub dirty: DirtyV0,
    pub custom: BTreeMap<String, String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MetadataV0 {
    pub git: GitV0,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GitV0 {
    #[serde(rename = "hashLength")]
    pub hash_length: Option<u64>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DirtyV0 {
    #[serde(rename = "ignoreUntracked")]
    pub ignore_untracked: Option<bool>,
}

/// The current file.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigV1 {
    pub schema_version: u32,
    pub prefix: Option<String>,
    pub dirty: DirtyV1,
    pub git: GitV1,
    pub stamp: StampV1,
    pub custom: BTreeMap<String, String>,
    pub bump: BumpV1,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DirtyV1 {
    pub counts: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GitV1 {
    pub hash: HashV1,
}

/// A length is read as text so that a word where a number belongs is told
/// apart from a number out of range.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HashV1 {
    pub short_length: Option<String>,
    pub medium_length: Option<String>,
}

/// A list given replaces the default rules of its target; none given keeps
/// them.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StampV1 {
    pub prerelease: Option<Vec<RuleV1>>,
    pub metadata: Option<Vec<RuleV1>>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RuleV1 {
    pub when: Vec<String>,
    pub value: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BumpV1 {
    pub pre_1_0: Option<String>,
}

impl From<ConfigV0> for ConfigV1 {
    fn from(old: ConfigV0) -> ConfigV1 {
        ConfigV1 {
            schema_version: 1,
            prefix: old.prefix,
            dirty: DirtyV1 {
                counts: old
                    .dirty
                    .ignore_untracked
                    .map(|ignore| if ignore { "tracked" } else { "all" }.to_string()),
            },
            git: GitV1 {
                hash: HashV1 {
                    short_length: old.metadata.git.hash_length.map(|n| n.to_string()),
                    medium_length: None,
                },
            },
            custom: old.custom,
            ..ConfigV1::default()
        }
    }
}

#[cfg(test)]
#[path = "schema.test.rs"]
mod tests;
