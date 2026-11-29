//! The stamp a build carries.
//!
//! Pure: the declared version, the repository's facts and the rules in; a
//! rendered version out. The clock and git are arguments, never called.
//!
//! ```text
//! v1.2.3                                              on a clean version tag
//! v1.2.4-dev.5.gabc1234                               5 commits past it
//! v1.2.4-dev.5.gabc1234.20261127T143000+dirty         a dirty tree
//! v1.2.4-dev.0.gabc1234.20261127T143000+dirty         dirty on the tag
//! v1.3.0-rc.1.gabc1234                                a declared pre-release
//! ```

mod datetime;
mod error;
mod glob;
mod rules;
mod stamp;

pub use datetime::UtcDateTime;
pub use error::{Error, EN_US};
pub use rules::{Condition, Rule, Target, Template};
pub use stamp::{stamp, Parts, RepoState, Stamp, Warning};
