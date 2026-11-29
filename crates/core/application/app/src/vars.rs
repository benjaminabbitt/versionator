//! `config vars`: every template variable and its value.

use coded_diagnostic::Report;
use versionator_emit::variables;

use crate::{App, Error, Options};

#[derive(Debug)]
pub struct VarsShown {
    /// Each variable's name and value, by name; a group's names dotted.
    pub entries: Vec<(String, String)>,
    pub warnings: Vec<Report>,
}

impl App<'_> {
    pub fn vars(&self, options: Options) -> Result<VarsShown, Error> {
        let resolved = self.resolve(options)?;
        let custom = resolved.custom(&[]);
        let entries = variables(&resolved.inputs(&custom)).entries();
        Ok(VarsShown {
            entries,
            warnings: resolved.warnings,
        })
    }
}

#[cfg(test)]
#[path = "vars.test.rs"]
mod tests;
