//! `output emit`: the version rendered in a language's or tool's format.

use std::path::PathBuf;

use coded_diagnostic::Report;
use versionator_emit::{variables, Format, Template};

use crate::show::deprecations;
use crate::{App, Error, Options};

#[derive(Clone, Default, Debug)]
pub struct EmitRequest {
    /// The format's template, when no other template is given.
    pub format: Option<Format>,
    /// `--template`.
    pub template: Option<String>,
    /// `--template-file`.
    pub template_file: Option<PathBuf>,
    /// `--set KEY=VALUE`.
    pub set: Vec<(String, String)>,
    /// `--output`: write the text to this file instead of printing it.
    pub output: Option<PathBuf>,
}

#[derive(Debug)]
pub struct Emitted {
    /// What to print: empty when it was written.
    pub text: String,
    pub written: Option<PathBuf>,
    pub warnings: Vec<Report>,
}

/// `emit dump`: a format's template as it is.
#[derive(Debug)]
pub struct Dumped {
    pub text: String,
    pub written: Option<PathBuf>,
}

impl App<'_> {
    pub fn emit(&self, options: Options, request: &EmitRequest) -> Result<Emitted, Error> {
        let source = match (&request.template, &request.template_file, request.format) {
            (Some(template), _, _) => template.clone(),
            (None, Some(file), _) => self.services.text_files.read(&self.in_cwd(file))?,
            (None, None, Some(format)) => format.source().to_string(),
            (None, None, None) => return Err(Error::EmitNeedsAFormat),
        };
        // The template is read before the repository is: a file that is not
        // there fails whatever else is wrong.
        let template = Template::parse(&source)?;
        let resolved = self.resolve(options)?;
        let custom = resolved.custom(&request.set);
        let rendered = template.render(&variables(&resolved.inputs(&custom)))?;
        let mut warnings = resolved.warnings.clone();
        warnings.extend(deprecations(&rendered));
        let (text, written) = self.deliver_text(rendered.text, request.output.as_ref())?;
        Ok(Emitted {
            text,
            written,
            warnings,
        })
    }

    pub fn dump(&self, format: Format, output: Option<&PathBuf>) -> Result<Dumped, Error> {
        let (text, written) = self.deliver_text(format.source().to_string(), output)?;
        Ok(Dumped { text, written })
    }
}

#[cfg(test)]
#[path = "emit.test.rs"]
mod tests;
