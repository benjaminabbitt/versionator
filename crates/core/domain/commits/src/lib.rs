//! What a range of commit messages asks of the version.
//!
//! Pure: messages in, a bump out. Reads `+semver:major|minor|patch|skip`
//! markers and conventional commits (`feat:`, `fix:`, `type!:`, a
//! `BREAKING CHANGE:` footer); the highest level wins and a skip beats all.
//! While the major is 0 a breaking change is a minor and a feature a patch,
//! unless `bump.pre_1_0` is `strict`.

mod analyze;
mod error;
mod kind;
mod parse;

pub use analyze::{analyze, Analysis, Context, Outcome};
pub use error::{Error, EN_US};
pub use kind::{Kind, Mode, Pre1_0};
pub use parse::{parse_commit, Format, ParsedCommit};
