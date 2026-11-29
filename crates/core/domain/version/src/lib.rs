//! SemVer versions: the grammar, precedence and the changes a release makes.
//!
//! Pure: text in, values out. The grammar is `docs/grammar/version.ebnf`
//! (SemVer 2.0.0 and the forms the VERSION file has held: a `v`/`V` prefix, a
//! partial version, a fourth revision number, Go pseudo-versions).

mod error;
mod identifier;
mod parse;
mod pseudo;
mod version;

pub use error::{Error, EN_US};
pub use identifier::Identifier;
pub use pseudo::{Pseudo, PseudoKind};
pub use version::{Form, Level, Prefix, Version};
