//! A version rendered in each language's and tool's format.
//!
//! Pure: values in, text out. A strict Mustache renderer (an unknown name is
//! an error), the variables a template can name, the 18 embedded templates
//! and the CI formatters. Reading the repository, the clock and the
//! environment, and writing files, are the adapters'.

mod ci;
mod error;
mod format;
mod mustache;
mod variables;

pub use ci::{
    branch as ci_branch, circleci_summary, github_env, github_output, github_summary, Provider,
    Variables,
};
pub use error::{Error, EN_US};
pub use format::Format;
pub use mustache::{Context, Deprecated, Rendered, Template, Value};
pub use variables::{variables, Facts, Inputs, ALIASES};
