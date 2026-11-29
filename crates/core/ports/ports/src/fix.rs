//! A diagnostic's fix: the message under the same code with `-fix`.

use std::fmt;

use coded_diagnostic::{Arg, Diagnostic, Report};

/// What to do about a diagnostic: its arguments under the code `<code>-fix`.
/// Not every diagnostic has a fix message; the catalog is asked.
#[derive(Debug)]
pub struct FixOf {
    report: Report,
    code: String,
}

impl FixOf {
    pub fn of(diagnostic: &dyn Diagnostic) -> FixOf {
        FixOf {
            report: Report::of(diagnostic),
            code: format!("{}-fix", diagnostic.code()),
        }
    }

    /// The same, boxed for a catalog's samples.
    pub fn boxed(diagnostic: &dyn Diagnostic) -> Box<dyn Diagnostic> {
        Box::new(FixOf::of(diagnostic))
    }
}

impl fmt::Display for FixOf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        coded_diagnostic::display(self, f)
    }
}

impl Diagnostic for FixOf {
    fn code(&self) -> &str {
        &self.code
    }

    fn args(&self) -> Vec<(&str, Arg)> {
        self.report.args()
    }
}

#[cfg(test)]
#[path = "fix.test.rs"]
mod tests;
