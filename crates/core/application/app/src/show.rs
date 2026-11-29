//! `output version`: the stamp, or a template rendered with it.

use coded_diagnostic::Report;
use versionator_emit::{variables, Rendered, Template};
use versionator_stamp::Stamp;

use crate::{App, Error, Options, Warning};

#[derive(Clone, Default, Debug)]
pub struct ShowRequest {
    /// `--template`: render this instead of printing the stamp.
    pub template: Option<String>,
    /// `--set KEY=VALUE`, over the configuration's custom variables.
    pub set: Vec<(String, String)>,
}

#[derive(Debug)]
pub struct Shown {
    pub stamp: Stamp,
    /// The template rendered, when one was asked for.
    pub rendered: Option<String>,
    pub warnings: Vec<Report>,
}

/// The reports of the old names a render used.
pub(crate) fn deprecations(rendered: &Rendered) -> impl Iterator<Item = Report> + '_ {
    rendered.deprecated.iter().map(|d| {
        Warning::DeprecatedVariable {
            old: d.old.clone(),
            new: d.new.clone(),
        }
        .report()
    })
}

impl App<'_> {
    pub fn show(&self, options: Options, request: &ShowRequest) -> Result<Shown, Error> {
        let resolved = self.resolve(options)?;
        let mut warnings = resolved.warnings.clone();
        let rendered = match &request.template {
            None => None,
            Some(source) => {
                let custom = resolved.custom(&request.set);
                let context = variables(&resolved.inputs(&custom));
                let out = Template::parse(source)?.render(&context)?;
                warnings.extend(deprecations(&out));
                Some(out.text)
            }
        };
        Ok(Shown {
            stamp: resolved.stamp,
            rendered,
            warnings,
        })
    }
}

#[cfg(test)]
#[path = "show.test.rs"]
mod tests;
