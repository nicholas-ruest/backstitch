//! Evidence context: turns observations into weighted "A happened before B" constraints.
//! Every constraint keeps its reason so the user can see and overrule it.
use bs_cues::Claim;
use bs_kernel::{Utterance, UtteranceId};
use bs_reference::Reference;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Kind of evidence, strongest last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reason {
    /// Position in curated notes.
    NotesOrder,
    /// Position in a chat or transcript.
    ArrivalOrder,
    /// Comparable timestamps.
    Timestamp,
    /// A claim says it relies on another.
    Reliance,
    /// A claim says it replaces another.
    Replacement,
    /// The user said so.
    UserPin,
}

impl Reason {
    /// Weight fixed before evaluation (ADR-0011).
    pub fn weight(self) -> u32 {
        match self {
            Self::NotesOrder => 1,
            Self::ArrivalOrder => 4,
            Self::Timestamp => 6,
            Self::Reliance => 8,
            Self::Replacement => 10,
            Self::UserPin => 1_000,
        }
    }
}

/// One ordering constraint between claim indices.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Constraint {
    /// Earlier claim.
    pub before: usize,
    /// Later claim.
    pub after: usize,
    /// Evidence kind.
    pub reason: Reason,
}

/// Context needed to weigh line order.
pub struct Sources<'a> {
    /// Utterances by identity.
    pub utterances: &'a BTreeMap<UtteranceId, Utterance>,
    /// For each source index, true when line order is arrival order.
    pub sequential: &'a [bool],
}

/// Collect constraints from timestamps, line order, references and pins.
pub fn collect(
    claims: &[Claim],
    refs: &[Reference],
    src: &Sources<'_>,
    pins: &[(UtteranceId, UtteranceId)],
) -> Vec<Constraint> {
    let mut out = Vec::new();
    let mut push = |before: usize, after: usize, reason| {
        out.push(Constraint {
            before,
            after,
            reason,
        })
    };
    let at = |c: &Claim| src.utterances.get(&c.id).and_then(|u| u.at);
    for i in 0..claims.len() {
        for j in 0..claims.len() {
            let (a, b) = (&claims[i], &claims[j]);
            if let (Some(x), Some(y)) = (at(a), at(b)) {
                // Within a file that keeps arrival order, a clock that runs backwards means midnight
                // passed, so clock-only times add nothing there.
                let same_source = a.id.source == b.id.source;
                let clock_in_sequence = same_source
                    && x < 1440
                    && src
                        .sequential
                        .get(usize::from(a.id.source))
                        .copied()
                        .unwrap_or(false);
                if x < y && !clock_in_sequence && bs_timeline::comparable(x, y, same_source) {
                    push(i, j, Reason::Timestamp);
                }
            }
            if a.id.source == b.id.source && a.id.line < b.id.line {
                let seq = src
                    .sequential
                    .get(usize::from(a.id.source))
                    .copied()
                    .unwrap_or(false);
                push(
                    i,
                    j,
                    if seq {
                        Reason::ArrivalOrder
                    } else {
                        Reason::NotesOrder
                    },
                );
            }
        }
    }
    for r in refs {
        if let Some(to) = r.to {
            // In a source that keeps arrival order, a later line is a return to the old choice,
            // not the record that was replaced.
            let (a, b) = (claims[to].id, claims[r.from].id);
            let kept = src
                .sequential
                .get(usize::from(a.source))
                .copied()
                .unwrap_or(false);
            if a.source == b.source && a.line > b.line && kept {
                continue;
            }
            push(
                to,
                r.from,
                match r.relation {
                    bs_reference::Relation::Replaces => Reason::Replacement,
                    bs_reference::Relation::ReliesOn => Reason::Reliance,
                },
            );
        }
    }
    let index = |id: UtteranceId| claims.iter().position(|c| c.id == id);
    for &(x, y) in pins {
        if let (Some(i), Some(j)) = (index(x), index(y)) {
            push(i, j, Reason::UserPin);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_replacement_outweighs_timestamp() {
        assert!(Reason::Replacement.weight() > Reason::Timestamp.weight());
        assert!(Reason::Timestamp.weight() > Reason::NotesOrder.weight());
    }
    #[test]
    fn unknown_pin_is_ignored() {
        let u = BTreeMap::new();
        let id = UtteranceId { source: 0, line: 1 };
        assert!(collect(
            &[],
            &[],
            &Sources {
                utterances: &u,
                sequential: &[]
            },
            &[(id, id)]
        )
        .is_empty());
    }
}
