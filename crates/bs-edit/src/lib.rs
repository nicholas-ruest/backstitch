//! Correction context. The command log is the only mutable state; undo is truncate-and-replay.
use bs_kernel::{Error, UtteranceId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A correction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Command {
    /// `before` happened before `after`.
    Pin {
        /// Earlier.
        before: UtteranceId,
        /// Later.
        after: UtteranceId,
    },
    /// Move a line to a topic.
    Topic {
        /// Line.
        id: UtteranceId,
        /// New topic.
        topic: String,
    },
    /// The line is not a decision.
    Dismiss {
        /// Line.
        id: UtteranceId,
    },
    /// The user says an ordinary line is a decision.
    Mark {
        /// Line.
        id: UtteranceId,
        /// Topic.
        topic: String,
    },
    /// The user supplies a decision no source records.
    Supply {
        /// Text of the decision, in the user's words.
        text: String,
        /// Topic.
        topic: String,
    },
}

/// Effective corrections after replaying the log.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Corrections {
    /// Ordering pins.
    pub pins: Vec<(UtteranceId, UtteranceId)>,
    /// Topic overrides.
    pub topics: BTreeMap<UtteranceId, String>,
    /// Lines excluded.
    pub dismissed: BTreeSet<UtteranceId>,
    /// Lines the user marked as decisions, with topic.
    pub marked: BTreeMap<UtteranceId, String>,
    /// `(text, topic)` supplied by the user.
    pub supplied: Vec<(String, String)>,
}

fn label(s: &str, max: usize) -> Result<String, Error> {
    let s = s.trim();
    if s.is_empty() || s.len() > max || s.chars().any(char::is_control) {
        return Err(Error::Malformed(format!(
            "text must be 1 to {max} bytes on one line"
        )));
    }
    Ok(s.to_string())
}

/// Validate and fold the log. Later pins replace an earlier pin of the same pair.
pub fn replay(log: &[Command]) -> Result<Corrections, Error> {
    if log.len() > 500 {
        return Err(Error::TooLarge("more than 500 corrections".into()));
    }
    let mut c = Corrections::default();
    for cmd in log {
        match cmd {
            Command::Pin { before, after } => {
                if before == after {
                    return Err(Error::Rejected("a line cannot precede itself".into()));
                }
                c.pins.retain(|&(a, b)| {
                    !((a, b) == (*before, *after) || (a, b) == (*after, *before))
                });
                c.pins.push((*before, *after));
            }
            Command::Topic { id, topic } => {
                c.topics.insert(*id, label(topic, 40)?.to_lowercase());
            }
            Command::Dismiss { id } => {
                c.marked.remove(id);
                c.dismissed.insert(*id);
            }
            Command::Mark { id, topic } => {
                c.dismissed.remove(id);
                c.marked.insert(*id, label(topic, 40)?.to_lowercase());
            }
            Command::Supply { text, topic } => c
                .supplied
                .push((label(text, 280)?, label(topic, 40)?.to_lowercase())),
        }
    }
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn newest_pin_wins_and_invalid_is_rejected() {
        let id = |line| UtteranceId { source: 0, line };
        let c = replay(&[
            Command::Pin {
                before: id(1),
                after: id(2),
            },
            Command::Pin {
                before: id(2),
                after: id(1),
            },
        ])
        .unwrap();
        assert_eq!(c.pins, vec![(id(2), id(1))]);
        assert!(replay(&[Command::Pin {
            before: id(1),
            after: id(1)
        }])
        .is_err());
        assert!(replay(&[Command::Supply {
            text: " ".into(),
            topic: "x".into()
        }])
        .is_err());
    }
}
