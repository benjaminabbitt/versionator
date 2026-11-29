//! The `CiOutput` port: where a CI provider wants the variables.
//!
//! GitHub Actions takes them by appending to the files `GITHUB_OUTPUT` (step
//! outputs, names lower-cased with dashes) and `GITHUB_ENV`; CircleCI by
//! appending to `BASH_ENV`. Outside those files, or for any other provider,
//! the variables are the text the command prints.

mod error;
mod files;

#[cfg(test)]
pub use error::diagnostic_samples;
pub use error::{Error, EN_US};
pub use files::{CiFiles, Targets};
