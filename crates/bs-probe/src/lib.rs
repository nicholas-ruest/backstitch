//! Probe context, adapted from the probe-and-prune loop of Farsight (arXiv:2612.38503v1).
//!
//! An order between two decisions of a topic is an unfilled cell with a two-value domain. The
//! query is "which decision is current?". A cell can change that answer only if both decisions
//! can still be the latest; a decision already certainly followed by another cannot. After each
//! answer the analysis is recomputed and probed again, until no cell can affect the result.
//!
//! Invariant: with consistent answers, and existing certain evidence being true, the settled
//! decision equals the one obtained by asking every pair. A topic with k open candidates needs
//! exactly k-1 questions. Probing is O(decisions) on top of analysis.
use bs_engine::Analysis;
use bs_kernel::UtteranceId;
use bs_status::Status;
use serde::{Deserialize, Serialize};

/// The next question for one topic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Probe {
    /// Topic.
    pub topic: String,
    /// One candidate.
    pub first: UtteranceId,
    /// Another candidate.
    pub second: UtteranceId,
    /// Questions left for this topic, including this one.
    pub remaining: usize,
}

/// One probe per unsettled topic. Superseded decisions are pruned.
pub fn probe(a: &Analysis) -> Vec<Probe> {
    let mut out: Vec<Probe> = Vec::new();
    let mut seen: Option<&str> = None;
    for d in &a.decisions {
        if seen == Some(d.topic.as_str()) {
            continue;
        }
        let open: Vec<UtteranceId> = a
            .decisions
            .iter()
            .filter(|x| x.topic == d.topic && x.status == Status::Contested)
            .map(|x| x.id)
            .collect();
        seen = Some(d.topic.as_str());
        // Above the exact bound no answer can make anything certain, so asking would never end.
        if a.decisions.iter().filter(|x| x.topic == d.topic).count() > bs_order::EXACT_LIMIT {
            continue;
        }
        if let [first, second, ..] = open.as_slice() {
            out.push(Probe {
                topic: d.topic.clone(),
                first: *first,
                second: *second,
                remaining: open.len() - 1,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bs_edit::Command;
    use bs_engine::analyze;
    use bs_source::{Kind, Source};

    fn notes(text: &str) -> Vec<Source> {
        vec![Source {
            name: "n".into(),
            kind: Kind::Notes,
            content: text.into(),
        }]
    }

    #[test]
    fn pruned_decisions_are_never_asked_and_answers_settle() {
        let s = notes("[q] decided alpha\n[q] switch to bravo instead of alpha\n[q] decided carol\n[q] decided delta");
        let mut log = Vec::new();
        for _ in 0..2 {
            let a = analyze(&s, &log).unwrap();
            let p = probe(&a).remove(0);
            // alpha is already replaced, so it is never part of a question.
            assert!(p.first.line != 1 && p.second.line != 1);
            log.push(Command::Pin {
                before: p.first,
                after: p.second,
            });
        }
        let a = analyze(&s, &log).unwrap();
        assert!(probe(&a).is_empty());
        assert_eq!(
            a.decisions
                .iter()
                .filter(|d| d.status == Status::Current)
                .count(),
            1
        );
    }
    #[test]
    fn oversized_topics_are_not_asked() {
        let text: String = (0..13)
            .map(|i| format!("[q] decided option{i}\n"))
            .collect();
        assert!(probe(&analyze(&notes(&text), &[]).unwrap()).is_empty());
    }
    #[test]
    fn a_settled_desk_asks_nothing() {
        assert!(probe(&analyze(&notes("[q] decided alpha"), &[]).unwrap()).is_empty());
    }
}
