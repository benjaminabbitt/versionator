//! The `ConfigStore` port over `.versionator.yaml`, read through tidemark: the
//! file declares its `schema_version`, and a file of an older generation (the
//! Go program's has none) is carried up in memory when it is read. Reading
//! writes nothing. Keys no generation knows are ignored.

mod error;
mod legacy;
mod rewrite;
mod schema;
mod settings;
mod store;
#[cfg(test)]
mod testing;
#[cfg(test)]
#[path = "lib.test.rs"]
mod tests;

#[cfg(test)]
pub use error::diagnostic_samples;
pub use error::{Error, Migrated, EN_US};
/// The JSON Schema of the schema-1 configuration.
pub const SCHEMA: &str = include_str!("../config.schema.json");

pub use store::{ConfigFile, CONFIG_FILE};
