//! What the configuration file says that the application acts on.

use std::path::PathBuf;
use std::str::FromStr;

use coded_diagnostic::Report;
use versionator_commits::Pre1_0;
use versionator_stamp::{HashLengths, Template};

/// `dirty.counts`: what makes a tree dirty.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum DirtyCounts {
    /// Tracked files that changed, and untracked ones.
    #[default]
    All,
    /// Tracked files only.
    Tracked,
}

impl FromStr for DirtyCounts {
    type Err = ();

    fn from_str(text: &str) -> Result<DirtyCounts, ()> {
        match text {
            "all" => Ok(DirtyCounts::All),
            "tracked" => Ok(DirtyCounts::Tracked),
            _ => Err(()),
        }
    }
}

/// The configuration, at the current schema version, with every default
/// applied.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Settings {
    /// `prefix`: none when the file does not give one.
    pub prefix: Option<String>,
    pub dirty: DirtyCounts,
    pub hash_lengths: HashLengths,
    /// The stamp's rules.
    pub template: Template,
    /// `custom`: variables of the user's, in the file's order.
    pub custom: Vec<(String, String)>,
    pub pre_1_0: Pre1_0,
    /// `updates`: the fields the version is written into besides VERSION.
    pub updates: Vec<Update>,
    pub release: Release,
}

/// One field of a file the version is written into.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Update {
    pub file: String,
    pub path: String,
    /// A Mustache template of the version.
    pub template: String,
    pub format: Option<String>,
}

/// `release`: what a release makes and what it calls them.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Release {
    /// A release branch is made.
    pub branch: bool,
    pub branch_prefix: String,
    pub tag_template: String,
    pub branch_template: String,
    pub message_template: String,
}

impl Default for Release {
    fn default() -> Release {
        Release {
            branch: true,
            branch_prefix: "release/".to_string(),
            tag_template: "{{prefix}}{{major_minor_patch}}{{prerelease_with_dash}}".to_string(),
            branch_template: "{{branch_prefix}}{{tag}}".to_string(),
            message_template:
                "Release {{major_minor_patch}}{{prerelease_with_dash}}{{metadata_with_plus}}"
                    .to_string(),
        }
    }
}

/// A configuration as loaded.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Loaded {
    pub settings: Settings,
    /// The file it was read from; none when there is none.
    pub path: Option<PathBuf>,
    /// What loading noticed (an old file migrated in memory), coded.
    pub warnings: Vec<Report>,
}

#[cfg(test)]
#[path = "settings.test.rs"]
mod tests;
