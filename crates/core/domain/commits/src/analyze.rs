//! The bump a range of commits implies.

use versionator_version::Level;

use crate::parse::{parse_commit, Format, ParsedCommit};
use crate::{Kind, Mode, Pre1_0};

/// What the bump depends on besides the commits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Context {
    /// The major of the version being bumped.
    pub major: u64,
    pub pre_1_0: Pre1_0,
}

impl Context {
    /// The kind a commit asks for here. While the major is 0 (and the rule is
    /// `unstable`) a breaking change is a minor and a feature a patch; a
    /// `+semver:` marker is an order, and stays.
    fn effective(&self, commit: &ParsedCommit) -> Kind {
        let softened =
            commit.format != Format::Marker && self.major == 0 && self.pre_1_0 == Pre1_0::Unstable;
        match (softened, commit.kind) {
            (true, Kind::Major) => Kind::Minor,
            (true, Kind::Minor) => Kind::Patch,
            (_, kind) => kind,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Analysis {
    /// The kind that won, after the rule.
    pub bump: Kind,
    /// The commits read, as written; a skip stops the reading there.
    pub commits: Vec<ParsedCommit>,
    /// Index of the commit that set `bump`: the first of the highest kind.
    pub triggering: Option<usize>,
    /// How many messages there were.
    pub count: usize,
}

/// What to do with the version.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    /// A `+semver:skip` at `commit`: no bump.
    Skip { commit: usize },
    /// Nothing asks for a bump.
    Nothing,
    /// Bump `level`, because of `commit`.
    Bump { level: Level, commit: usize },
}

impl Analysis {
    pub fn outcome(&self) -> Outcome {
        match (self.bump.level(), self.triggering) {
            (Some(level), Some(commit)) => Outcome::Bump { level, commit },
            // Only a skip has a triggering commit and no level.
            (None, Some(commit)) => Outcome::Skip { commit },
            _ => Outcome::Nothing,
        }
    }
}

/// The highest kind among `messages` (newest first or last, as given: a tie
/// goes to the first). A skip anywhere wins at once.
pub fn analyze<S: AsRef<str>>(messages: &[S], mode: Mode, context: Context) -> Analysis {
    let mut analysis = Analysis {
        bump: Kind::None,
        commits: Vec::with_capacity(messages.len()),
        triggering: None,
        count: messages.len(),
    };
    // reprise:accept-drift: the same loop shape over unrelated data
    for (index, message) in messages.iter().enumerate() {
        let commit = parse_commit(message.as_ref(), mode);
        let kind = context.effective(&commit);
        analysis.commits.push(commit);
        if kind == Kind::Skip {
            analysis.bump = Kind::Skip;
            analysis.triggering = Some(index);
            return analysis;
        }
        if kind > analysis.bump {
            analysis.bump = kind;
            analysis.triggering = Some(index);
        }
    }
    analysis
}

#[cfg(test)]
#[path = "analyze.test.rs"]
mod tests;
