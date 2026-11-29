//! The VERSION file and the other text files the commands read and write, over
//! the file-system seam.
//!
//! Finding a VERSION file never creates one: a project without it is the
//! caller's to report.

mod error;
mod files;

#[cfg(test)]
pub use error::diagnostic_samples;
pub use error::{Error, EN_US};
pub use files::{TextFile, VersionFile, VERSION_FILE};
