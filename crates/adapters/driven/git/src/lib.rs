//! The ports over git processes: where the repository is and what HEAD is,
//! asked of the git command line.
//!
//! Tags are `<scope><prefix><strict semver>`; the highest SemVer reachable
//! from HEAD is what commits are counted from (first parent), and a
//! repository with none is counted from its first commit. The tree's tags and
//! HEAD are only read.

mod error;
mod publish;
mod repository;
mod runner;
mod tags;

#[cfg(test)]
pub use error::diagnostic_samples;
pub use error::{Error, EN_US};
pub use runner::Git;
pub use tags::{select, Names, Selection, Tag};
