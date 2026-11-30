//! What each command answers, as the json document it is under `--format
//! json`.

use std::collections::BTreeMap;

use serde::Serialize;
use versionator_stamp::{Parts, Stamp};

/// The stamped version and the facts it was made from.
#[derive(Serialize)]
pub struct VersionAnswer {
    pub stamp: String,
    pub parts: PartsAnswer,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendered: Option<String>,
}

#[derive(Serialize)]
pub struct PartsAnswer {
    pub core: String,
    pub prerelease: String,
    pub on_tag: bool,
    pub dirty: bool,
    pub hash: String,
    pub latest_tag: Option<String>,
    pub latest_version: Option<String>,
    pub commits_since: u64,
}

impl VersionAnswer {
    pub fn of(stamp: &Stamp, rendered: Option<String>) -> VersionAnswer {
        let Parts {
            core,
            prerelease,
            on_tag,
            dirty,
            hash,
            latest_tag,
            latest_version,
            commits_since,
        } = stamp.parts.clone();
        VersionAnswer {
            stamp: stamp.text(),
            parts: PartsAnswer {
                core,
                prerelease,
                on_tag,
                dirty,
                hash,
                latest_tag,
                latest_version,
                commits_since,
            },
            rendered,
        }
    }
}

/// Every template variable and its value, by name.
#[derive(Serialize)]
pub struct VarsAnswer {
    pub variables: BTreeMap<String, String>,
}

/// A document the command made: what to print, or where it was written.
#[derive(Serialize)]
pub struct TextAnswer {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<&'static str>,
    pub text: String,
    pub written: Option<String>,
}

impl TextAnswer {
    /// A document that was printed, or written to `written`.
    pub fn new(
        provider: Option<&'static str>,
        text: String,
        written: Option<std::path::PathBuf>,
    ) -> TextAnswer {
        TextAnswer {
            provider,
            text,
            written: written.map(|path| path.display().to_string()),
        }
    }
}

/// What `set` wrote.
#[derive(Serialize)]
pub struct SetAnswer {
    pub from: String,
    pub to: String,
    pub written: Vec<String>,
}

/// What `bump` did, or would do.
#[derive(Serialize)]
pub struct BumpAnswer {
    pub from: String,
    pub to: String,
    pub changed: bool,
    pub level: Option<String>,
    pub because: Option<String>,
    pub dry_run: bool,
    pub written: Vec<String>,
}

/// What `release` made.
#[derive(Serialize)]
pub struct ReleaseAnswer {
    pub tag: String,
    pub branch: Option<String>,
    pub already: bool,
    pub committed: Vec<String>,
    pub updated: usize,
    pub pushed_to: Option<String>,
}

/// The files `init` wrote.
#[derive(Serialize)]
pub struct InitAnswer {
    pub written: Vec<String>,
}

#[cfg(test)]
#[path = "render.test.rs"]
mod tests;
