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
