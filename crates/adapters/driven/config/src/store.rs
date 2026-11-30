//! The `ConfigStore` port over `.versionator.yaml`.

use std::path::Path;

use coded_diagnostic::Report;
use file_system::Fs;
use tidemark::{Registry, Unstamped};
use tidemark_files::{load, FilesError, Layout, Loader};
use tidemark_yaml::Yaml;
use versionator_ports::{ConfigStore, Loaded, PortError, PortResult, Settings};

use crate::error::Migrated;
use crate::legacy::unknown_keys;
use crate::schema::{ConfigV0, ConfigV1, Note};
use crate::settings::settings_of;
use crate::Error;

/// The configuration's file name.
pub const CONFIG_FILE: &str = ".versionator.yaml";

/// The key the schema version is under.
pub(crate) const SCHEMA_VERSION: &str = "schema_version";

/// The generation of the Go program's file, which has no version.
pub(crate) const GO_GENERATION: u32 = 0;

/// The current generation.
pub(crate) const CURRENT: u32 = 1;

fn layout() -> Layout<Yaml> {
    Layout::new(Yaml::default())
        .root_key(SCHEMA_VERSION)
        .unstamped(Unstamped::As(GO_GENERATION))
        .at::<ConfigV0>(GO_GENERATION)
        .at::<ConfigV1>(CURRENT)
}

fn registry() -> Registry<ConfigV1> {
    Registry::builder(GO_GENERATION, CURRENT)
        .forward::<ConfigV0, ConfigV1>(GO_GENERATION)
        .build()
        .expect("the configuration's steps reach the current generation")
}

/// The configuration read from the project's directory.
#[derive(Debug)]
pub struct ConfigFile<'a> {
    pub(crate) fs: &'a dyn Fs,
    layout: Layout<Yaml>,
    registry: Registry<ConfigV1>,
}

impl<'a> ConfigFile<'a> {
    pub fn new(fs: &'a dyn Fs) -> ConfigFile<'a> {
        ConfigFile {
            fs,
            layout: layout(),
            registry: registry(),
        }
    }
}

fn unreadable(path: &Path, cause: &FilesError) -> PortError {
    PortError::failed(Report::of(&Error::Unreadable {
        path: path.display().to_string(),
        cause: Report::of(cause),
    }))
}

impl ConfigFile<'_> {
    /// The keys of the Go file that no generation knows.
    fn unknown_keys(&self, path: &Path) -> Vec<Note> {
        let tree = self
            .fs
            .read_to_string(path)
            .ok()
            .and_then(|text| Yaml::default().tree(&text).ok());
        tree.map(|tree| unknown_keys(&tree))
            .unwrap_or_default()
            .into_iter()
            .map(|key| Note::KeyDropped { key })
            .collect()
    }
}

impl ConfigStore for ConfigFile<'_> {
    fn load(&self, dir: &Path) -> PortResult<Loaded> {
        let path = dir.join(CONFIG_FILE);
        if !self.fs.exists(&path).unwrap_or(false) {
            return Ok(Loaded {
                settings: Settings::default(),
                path: None,
                warnings: vec![],
            });
        }
        let loaded = load(self.fs, &path, &self.layout, &self.registry)
            .map_err(|cause| unreadable(&path, &cause))?;
        let text = path.display().to_string();
        let warnings = if loaded.migrated.changed() {
            vec![Report::of(&Migrated {
                path: text.clone(),
                from: loaded.migrated.from,
                to: loaded.migrated.to,
            })]
        } else {
            vec![]
        };
        let mut warnings = warnings;
        let mut config = loaded.object().clone();
        if loaded.migrated.from == GO_GENERATION {
            config.notes.extend(self.unknown_keys(&path));
        }
        warnings.extend(config.notes.iter().map(|note| Report::of(note)));
        let settings =
            settings_of(config, &text).map_err(|error| PortError::failed(Report::of(&error)))?;
        Ok(Loaded {
            settings,
            path: Some(path),
            warnings,
        })
    }
}

#[cfg(test)]
#[path = "store.test.rs"]
mod tests;
