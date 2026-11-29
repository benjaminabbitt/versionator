//! The `FileUpdates` port: one field of a JSON, YAML or TOML file replaced
//! where it stands, every other byte of the file kept.
//!
//! The files belong to other tools: they are edited as they are, never given
//! a schema version. Every update is made on the text first and nothing is
//! written here: the caller writes the rewrites when all of them are good.

mod error;
mod updates;

#[cfg(test)]
pub use error::diagnostic_samples;
pub use error::{Error, EN_US};
pub use updates::FileEdits;
