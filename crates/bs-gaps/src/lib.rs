//! Gap context: turns analysis into actionable findings. It never invents the missing content.
use bs_kernel::UtteranceId;
use bs_reference::Reference;
use bs_status::Status;
use serde::{Deserialize, Serialize};

/// A problem in the handoff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Finding {
    /// A line names a decision no source records.
    Missing {
        /// Referring line.
        at: UtteranceId,
        /// Words used.
        phrase: String,
    },
    /// The topic's latest decision cannot be determined.
    Unordered {
        /// Topic.
        topic: String,
        /// Candidates for latest.
        candidates: Vec<UtteranceId>,
    },
    /// A live decision rests on a superseded one.
    Stale {
        /// The decision that may need revisiting.
        at: UtteranceId,
        /// What it relied on.
        relies_on: UtteranceId,
    },
    /// Reliance statements form a loop.
    Circular {
        /// One side.
        at: UtteranceId,
        /// Other side.
        other: UtteranceId,
    },
    /// A change that names no earlier decision and sits alone, so what it replaced is unknown.
    Unanchored {
        /// Line.
        at: UtteranceId,
    },
    /// Topic exceeds the exact solver bound.
    Oversized {
        /// Topic.
        topic: String,
    },
}

/// Missing-record findings, one per referring line and phrase.
pub fn missing(refs: &[Reference], ids: &[UtteranceId]) -> Vec<Finding> {
    refs.iter()
        .filter(|r| r.to.is_none())
        .map(|r| Finding::Missing {
            at: ids[r.from],
            phrase: r.phrase.clone(),
        })
        .collect()
}

/// Live dependents of superseded claims.
pub fn stale(
    statuses: &[Status],
    ids: &[UtteranceId],
    dependents: impl Fn(usize) -> Vec<usize>,
) -> Vec<Finding> {
    (0..ids.len())
        .filter(|&i| statuses[i] == Status::Superseded)
        .flat_map(|i| {
            dependents(i)
                .into_iter()
                .filter(|&d| statuses[d] != Status::Superseded)
                .map(move |d| Finding::Stale {
                    at: ids[d],
                    relies_on: ids[i],
                })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_only_flags_live_dependents() {
        let id = |line| UtteranceId { source: 0, line };
        let f = stale(
            &[Status::Superseded, Status::Current, Status::Superseded],
            &[id(1), id(2), id(3)],
            |i| if i == 0 { vec![1, 2] } else { vec![] },
        );
        assert_eq!(
            f,
            vec![Finding::Stale {
                at: id(2),
                relies_on: id(1)
            }]
        );
    }
}
