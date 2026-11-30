//! The configuration file edited where it stands: carried to the current
//! generation, then changed by key path, every comment and every key no edit
//! names kept.

use std::path::Path;

use coded_diagnostic::Report;
use file_system::Perms;
use os::Mode;
use tidemark_files::{edit, to_value, DocPath, Edit, FilesError, Loader, Segment, Value, Writer};
use tidemark_yaml::Yaml;
use versionator_ports::{
    ConfigEdit, ConfigEdits, ConfigValue, ConfigWritten, PortError, PortResult,
};

use crate::schema::{ConfigV0, ConfigV1};
use crate::settings::settings_of;
use crate::store::{ConfigFile, CONFIG_FILE, CURRENT, GO_GENERATION, SCHEMA_VERSION};
use crate::Error;

/// What a new file starts as.
const NEW_FILE: &str = "schema_version: 1\n";

fn unreadable(path: &Path, cause: &FilesError) -> Error {
    Error::Unreadable {
        path: path.display().to_string(),
        cause: Report::of(cause),
    }
}

fn failed(error: &Error) -> PortError {
    PortError::failed(Report::of(error))
}

/// The version the text declares: none is the Go program's file.
fn generation(tree: &Value) -> Result<u32, String> {
    match tree {
        Value::Map(entries) => match entries.iter().find(|(key, _)| key == SCHEMA_VERSION) {
            None => Ok(GO_GENERATION),
            Some((_, Value::Int(n))) => u32::try_from(*n).map_err(|_| n.to_string()),
            Some((_, other)) => Err(other.kind().to_string()),
        },
        _ => Ok(GO_GENERATION),
    }
}

/// `text` at the current generation: the Go file's keys carried to the ones
/// they became, as edits to its own text.
fn current(path: &Path, form: &Yaml, text: &str) -> Result<String, Error> {
    let bad = |cause: &FilesError| unreadable(path, cause);
    let tree = form.tree(text).map_err(|cause| bad(&cause))?;
    let found = generation(&tree).map_err(|found| Error::InvalidValue {
        path: path.display().to_string(),
        key: SCHEMA_VERSION,
        value: found,
        allowed: "a whole number",
    })?;
    if found == CURRENT {
        return Ok(text.to_string());
    }
    if found != GO_GENERATION {
        return Err(Error::TooNew {
            path: path.display().to_string(),
            found,
            current: CURRENT,
        });
    }
    let old: ConfigV0 = form.read(text).map_err(|cause| bad(&cause))?;
    let new = ConfigV1::from(old.clone());
    let (old, new) = (
        to_value(&old).map_err(|cause| bad(&cause))?,
        to_value(&new).map_err(|cause| bad(&cause))?,
    );
    let (edits, _) = edit::fit(&tree, &new, edit::diff(&old, &new)).map_err(|cause| bad(&cause))?;
    form.apply(text, &edits).map_err(|cause| bad(&cause))
}

fn value_of(value: &ConfigValue) -> Value {
    match value {
        ConfigValue::Text(text) => Value::Str(text.clone()),
        ConfigValue::List(items) => Value::Seq(items.iter().map(value_of).collect()),
        ConfigValue::Map(entries) => Value::Map(
            entries
                .iter()
                .map(|(key, value)| (key.clone(), value_of(value)))
                .collect(),
        ),
    }
}

fn path_of(keys: &[String]) -> DocPath {
    DocPath::of(keys.iter().map(|key| Segment::Key(key.clone())).collect())
}

/// The edit that makes `path` hold `value`: a set where it is there, else an
/// insert of the first key the document lacks, holding what is below it.
fn set_edit(tree: &Value, keys: &[String], value: &Value) -> Edit {
    let mut present = 0;
    while present < keys.len() && tree.get(&path_of(&keys[..=present])).is_some() {
        present += 1;
    }
    if present == keys.len() {
        return Edit::Set {
            path: path_of(keys),
            value: value.clone(),
        };
    }
    let nested = keys[present + 1..]
        .iter()
        .rev()
        .fold(value.clone(), |inner, key| {
            Value::Map(vec![(key.clone(), inner)])
        });
    Edit::Insert {
        path: path_of(&keys[..=present]),
        value: nested,
    }
}

fn apply(path: &Path, form: &Yaml, text: &str, edits: &[ConfigEdit]) -> Result<String, Error> {
    let mut text = text.to_string();
    for change in edits {
        let tree = form.tree(&text).map_err(|cause| unreadable(path, &cause))?;
        let edit = match change {
            ConfigEdit::Set { path, value } => set_edit(&tree, path, &value_of(value)),
            ConfigEdit::Remove { path } => {
                if tree.get(&path_of(path)).is_none() {
                    continue;
                }
                Edit::Remove {
                    path: path_of(path),
                }
            }
        };
        text = form
            .apply(&text, &[edit])
            .map_err(|cause| unreadable(path, &cause))?;
    }
    Ok(text)
}

impl ConfigFile<'_> {
    fn rewrite(&self, dir: &Path, edits: &[ConfigEdit]) -> Result<ConfigWritten, PortError> {
        let path = dir.join(CONFIG_FILE);
        let form = Yaml::default();
        let existing = if self.fs.exists(&path).unwrap_or(false) {
            Some(self.fs.read_to_string(&path).map_err(|cause| {
                failed(&Error::Io {
                    path: path.display().to_string(),
                    cause: cause.to_string(),
                })
            })?)
        } else {
            None
        };
        let before = existing.clone().unwrap_or_else(|| NEW_FILE.to_string());
        let migrated = current(&path, &form, &before).map_err(|e| failed(&e))?;
        let text = apply(&path, &form, &migrated, edits).map_err(|e| failed(&e))?;
        // The result must be a configuration the settings take.
        let shown = path.display().to_string();
        let config: ConfigV1 = form
            .read(&text)
            .map_err(|cause| failed(&unreadable(&path, &cause)))?;
        settings_of(config, &shown).map_err(|error| PortError::declined(Report::of(&error)))?;
        if existing.as_deref() != Some(text.as_str()) {
            self.fs
                .write_atomic(&path, text.as_bytes(), Perms::KeepOr(Mode::FILE))
                .map_err(|cause| {
                    failed(&Error::Io {
                        path: shown,
                        cause: cause.to_string(),
                    })
                })?;
        }
        Ok(ConfigWritten {
            created: existing.is_none(),
            migrated: existing.is_some_and(|before| {
                form.tree(&before)
                    .ok()
                    .and_then(|tree| generation(&tree).ok())
                    .is_some_and(|found| found != CURRENT)
            }),
            path,
        })
    }
}

impl ConfigEdits for ConfigFile<'_> {
    fn edit(&self, dir: &Path, edits: &[ConfigEdit]) -> PortResult<ConfigWritten> {
        self.rewrite(dir, edits)
    }
}

#[cfg(test)]
#[path = "rewrite.test.rs"]
mod tests;
