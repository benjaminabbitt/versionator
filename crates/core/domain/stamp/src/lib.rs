//! The stamp a build carries.
//!
//! Pure: the declared version, the repository's facts and the rules in; a
//! rendered version out. The clock and git are arguments, never called.
//!
//! ```text
//! v1.2.3                                             on a clean version tag
//! v1.2.4-dev.5+gabc1234                              5 commits past it
//! v1.2.4-dev.5+gabc1234.20261127T143000Z             a dirty tree
//! v1.2.4-dev.0+gabc1234.20261127T143000Z             dirty on the tag
//! v1.3.0-dev.5+gabc1234                              VERSION ahead of the tag
//! v1.3.0-rc.1.dev.5+gabc1234                         a declared pre-release
//! v0.1.0-dev.42+gabc1234                             no release tag yet
//! ```
//!
//! Ordering is in the pre-release (`dev.<count>`), identity in the build
//! metadata (the hash, the datetime): the shape setuptools_scm uses, in SemVer.

mod datetime;
mod error;
mod glob;
mod hash;
mod rules;
mod stamp;

pub use datetime::UtcDateTime;
pub use error::{Error, Warning, EN_US};
pub use hash::HashLengths;
pub use rules::{Condition, Rule, Target, Template};
pub use stamp::{stamp, Parts, RepoState, Stamp};
