//! The 18 output formats and their templates.
//!
//! The templates are the Go build's, with the variables under their current
//! names. They are compiled into the crate: nothing is read at run time.

use std::str::FromStr;

use crate::mustache::{Context, Rendered, Template};
use crate::Error;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Python,
    Json,
    Yaml,
    Go,
    C,
    CHeader,
    Cpp,
    CppHeader,
    Js,
    Ts,
    Java,
    Kotlin,
    Csharp,
    Php,
    Swift,
    Ruby,
    Rust,
    Dart,
}

const ALL: [Format; 18] = [
    Format::Python,
    Format::Json,
    Format::Yaml,
    Format::Go,
    Format::C,
    Format::CHeader,
    Format::Cpp,
    Format::CppHeader,
    Format::Js,
    Format::Ts,
    Format::Java,
    Format::Kotlin,
    Format::Csharp,
    Format::Php,
    Format::Swift,
    Format::Ruby,
    Format::Rust,
    Format::Dart,
];

impl Format {
    pub fn all() -> &'static [Format] {
        &ALL
    }

    /// The name on the command line.
    pub fn name(self) -> &'static str {
        match self {
            Format::Python => "python",
            Format::Json => "json",
            Format::Yaml => "yaml",
            Format::Go => "go",
            Format::C => "c",
            Format::CHeader => "c-header",
            Format::Cpp => "cpp",
            Format::CppHeader => "cpp-header",
            Format::Js => "js",
            Format::Ts => "ts",
            Format::Java => "java",
            Format::Kotlin => "kotlin",
            Format::Csharp => "csharp",
            Format::Php => "php",
            Format::Swift => "swift",
            Format::Ruby => "ruby",
            Format::Rust => "rust",
            Format::Dart => "dart",
        }
    }

    /// Every name, comma-separated.
    pub fn names() -> String {
        ALL.iter()
            .map(|format| format.name())
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The template, as it is dumped for a user to start from.
    pub fn source(self) -> &'static str {
        match self {
            Format::Python => include_str!("../templates/python.tmpl"),
            Format::Json => include_str!("../templates/json.tmpl"),
            Format::Yaml => include_str!("../templates/yaml.tmpl"),
            Format::Go => include_str!("../templates/go.tmpl"),
            Format::C => include_str!("../templates/c.tmpl"),
            Format::CHeader => include_str!("../templates/c-header.tmpl"),
            Format::Cpp => include_str!("../templates/cpp.tmpl"),
            Format::CppHeader => include_str!("../templates/cpp-header.tmpl"),
            Format::Js => include_str!("../templates/js.tmpl"),
            Format::Ts => include_str!("../templates/ts.tmpl"),
            Format::Java => include_str!("../templates/java.tmpl"),
            Format::Kotlin => include_str!("../templates/kotlin.tmpl"),
            Format::Csharp => include_str!("../templates/csharp.tmpl"),
            Format::Php => include_str!("../templates/php.tmpl"),
            Format::Swift => include_str!("../templates/swift.tmpl"),
            Format::Ruby => include_str!("../templates/ruby.tmpl"),
            Format::Rust => include_str!("../templates/rust.tmpl"),
            Format::Dart => include_str!("../templates/dart.tmpl"),
        }
    }

    pub fn render(self, context: &Context) -> Result<Rendered, Error> {
        Template::parse(self.source())?.render(context)
    }
}

impl FromStr for Format {
    type Err = Error;

    // reprise:accept-drift: parsing two unrelated enums from their names
    fn from_str(text: &str) -> Result<Format, Error> {
        ALL.iter()
            .copied()
            .find(|format| format.name() == text)
            .ok_or_else(|| Error::UnsupportedFormat {
                format: text.to_string(),
                supported: Format::names(),
            })
    }
}

#[cfg(test)]
#[path = "format.test.rs"]
mod tests;
