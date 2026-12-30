//! Shared kernel: identifiers, source spans, input bounds and the error type.
use serde::{Deserialize, Serialize};
use std::fmt;

/// Hard limits applied to untrusted input.
pub const MAX_SOURCES: usize = 12;
/// Maximum bytes accepted for one source.
pub const MAX_SOURCE_BYTES: usize = 64 * 1024;
/// Maximum utterances across a workspace.
pub const MAX_UTTERANCES: usize = 2_000;

/// Stable utterance identity: source index and 1-based line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct UtteranceId {
    /// Index of the source in the workspace.
    pub source: u16,
    /// 1-based line (or block) number inside the source.
    pub line: u32,
}

impl fmt::Display for UtteranceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "S{}:L{}", self.source + 1, self.line)
    }
}

/// Where a statement came from. Never merged silently.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    /// Read directly from a source line.
    Observed,
    /// Derived by a rule from observed lines.
    Inferred,
    /// Entered or confirmed by the user.
    User,
    /// Authored sample data.
    Synthetic,
}

/// One normalised line of input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Utterance {
    /// Identity.
    pub id: UtteranceId,
    /// Speaker when the source names one.
    pub speaker: Option<String>,
    /// Minutes since the Unix epoch, or since midnight when only a clock time is given.
    pub at: Option<i64>,
    /// Text with speaker and time prefixes removed.
    pub text: String,
}

/// Failures surfaced to callers. None of them mutate accepted state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Error {
    /// A documented bound was exceeded.
    TooLarge(String),
    /// Input could not be parsed.
    Malformed(String),
    /// A referenced identity does not exist.
    Unknown(String),
    /// The requested change contradicts an invariant.
    Rejected(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge(m) => write!(f, "too large: {m}"),
            Self::Malformed(m) => write!(f, "malformed: {m}"),
            Self::Unknown(m) => write!(f, "unknown: {m}"),
            Self::Rejected(m) => write!(f, "rejected: {m}"),
        }
    }
}
impl std::error::Error for Error {}

/// Lower-cased content words, used for matching. Stop words are dropped.
pub fn content_words(text: &str) -> Vec<String> {
    const STOP: &[&str] = &[
        "the", "a", "an", "to", "of", "for", "and", "or", "we", "is", "are", "be", "will", "on",
        "in", "it", "that", "this", "with", "as", "our", "let", "lets", "go", "decided",
        "decision", "agreed", "use", "using", "ll", "instead", "after", "because", "given", "per",
        "now", "not", "no", "longer", "so", "then", "from", "at",
    ];
    let mut out: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() > 1)
        .map(str::to_lowercase)
        .filter(|w| !STOP.contains(&w.as_str()))
        .collect();
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn id_is_human_readable() {
        assert_eq!(UtteranceId { source: 0, line: 7 }.to_string(), "S1:L7");
    }
    #[test]
    fn content_words_drop_stop_words_and_dedupe() {
        assert_eq!(
            content_words("We will use Postgres, postgres!"),
            vec!["postgres"]
        );
    }
}
