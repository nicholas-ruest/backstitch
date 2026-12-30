//! Claim extraction context. Deterministic English cue rules; this is not language understanding.
use bs_kernel::{Utterance, UtteranceId};
use serde::{Deserialize, Serialize};

/// What a line does to the decision record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Act {
    /// Commits to something.
    Decide,
    /// Withdraws or replaces something.
    Revise,
}

/// A decision claim anchored to one line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    /// Anchor line.
    pub id: UtteranceId,
    /// Kind of act.
    pub act: Act,
    /// Line text without the topic tag.
    pub text: String,
    /// Explicit `[tag]` if present.
    pub tag: Option<String>,
    /// Phrase naming what this replaces ("instead of X").
    pub replaces: Option<String>,
    /// Phrase naming an earlier decision this one relies on ("after the X decision").
    pub relies_on: Option<String>,
}

fn phrase_after<'a>(lower: &'a str, markers: &[&str]) -> Option<&'a str> {
    markers.iter().find_map(|m| {
        let at = lower.find(m)? + m.len();
        let tail = &lower[at..];
        let clause = tail
            .find([',', '.', ';', '!', '?', '('])
            .unwrap_or(tail.len());
        let end = [
            " after ",
            " given ",
            " because ",
            " based on ",
            " per ",
            " following ",
        ]
        .iter()
        .filter_map(|c| tail[..clause].find(c))
        .min()
        .unwrap_or(clause);
        let phrase = tail[..end].split(" decision").next().unwrap_or("").trim();
        (!phrase.is_empty()).then_some(phrase)
    })
}

/// A claim the user asserts for a line the rules did not pick up.
pub fn assert(u: &Utterance) -> Claim {
    detect(u).unwrap_or(Claim {
        id: u.id,
        act: Act::Decide,
        text: u.text.clone(),
        tag: None,
        replaces: None,
        relies_on: None,
    })
}

/// Cue present as a whole word and not negated ("not approved", "disagreed").
fn says(lower: &str, cue: &str) -> bool {
    lower.match_indices(cue).any(|(at, _)| {
        let head = &lower[..at];
        !head.ends_with(|c: char| c.is_alphabetic())
            && !["not ", "never ", "n't ", "yet to be "]
                .iter()
                .any(|n| head.ends_with(n))
    })
}

/// A conditional plan, or a refusal to change, commits nothing. Abstaining leaves the earlier
/// decision in place; a person can still mark the line by hand.
fn conditional_or_refused(lower: &str) -> bool {
    lower
        .split(|c: char| !c.is_alphabetic() && c != '\'')
        .any(|w| w == "if" || w == "unless")
        || [
            "not to switch",
            "not switch",
            "won't switch",
            "not to replace",
            "not replac",
            "won't replace",
            "not to move",
            "not moving",
        ]
        .iter()
        .any(|p| lower.contains(p))
}

/// Return a claim when the line commits, withdraws or replaces.
pub fn detect(u: &Utterance) -> Option<Claim> {
    let mut body = u.text.trim();
    let mut tag = None;
    if let Some((t, rest)) = body.strip_prefix('[').and_then(|r| r.split_once(']')) {
        tag = Some(t.trim().to_lowercase());
        body = rest.trim_start();
    }
    let lower = body.to_lowercase().replace('’', "'");
    // Questions and proposals are not decisions.
    if lower.ends_with('?')
        || ["should we", "maybe ", "could we", "proposal:", "what if"]
            .iter()
            .any(|p| lower.starts_with(p))
    {
        return None;
    }
    if ["not decided", "no decision", "haven't decided", "undecided"]
        .iter()
        .any(|p| lower.contains(p))
    {
        return None;
    }
    if conditional_or_refused(&lower) {
        return None;
    }
    let revise = [
        "instead of ",
        "revert",
        "no longer ",
        "scrap ",
        "cancel ",
        "replace ",
        "switching from ",
        "switch from ",
        "rolled back",
        "go back to ",
        "going back to ",
    ];
    let decide = [
        "decided",
        "decision:",
        "agreed",
        "we'll ",
        "we will ",
        "switching to ",
        "let's go with",
        "going with",
        "approved",
        "switch to",
        "we are using",
        "final:",
        "sticking with",
        "staying with",
        "we're keeping",
        "we are keeping",
    ];
    let act = if revise.iter().any(|c| says(&lower, c)) {
        Act::Revise
    } else if decide.iter().any(|c| says(&lower, c))
        || (says(&lower, "remains")
            && !["remains open", "remains unclear", "question", "remains to"]
                .iter()
                .any(|p| lower.contains(p)))
    {
        Act::Decide
    } else {
        return None;
    };
    let replaces = phrase_after(
        &lower,
        &[
            "instead of ",
            "switching from ",
            "switch from ",
            "no longer ",
            "replace ",
            "revert ",
            "scrap ",
            "cancel ",
        ],
    )
    .map(|p| {
        p.split(" with ")
            .next()
            .unwrap_or(p)
            .split(" to ")
            .next()
            .unwrap_or(p)
            .to_string()
    });
    let relies_on = phrase_after(
        &lower,
        &[
            "after the ",
            "given the ",
            "because of the ",
            "based on the ",
            "as agreed on ",
            "as decided on ",
            "per the ",
            "following the ",
        ],
    )
    .map(str::to_string);
    Some(Claim {
        id: u.id,
        act,
        text: body.to_string(),
        tag,
        replaces,
        relies_on,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn u(t: &str) -> Utterance {
        Utterance {
            id: UtteranceId { source: 0, line: 1 },
            speaker: None,
            at: None,
            text: t.into(),
        }
    }
    #[test]
    fn extracts_replacement_and_reliance() {
        let c = detect(&u(
            "[db] Let's go with Postgres instead of SQLite, given the hosting decision.",
        ))
        .unwrap();
        assert_eq!((c.act, c.tag.as_deref()), (Act::Revise, Some("db")));
        assert_eq!(c.replaces.as_deref(), Some("sqlite"));
        assert_eq!(c.relies_on.as_deref(), Some("hosting"));
    }
    #[test]
    fn phrases_stop_at_the_next_clause() {
        let c = detect(&u(
            "Switch to postgres instead of sqlite after the budget decision",
        ))
        .unwrap();
        assert_eq!(
            (c.replaces.as_deref(), c.relies_on.as_deref()),
            (Some("sqlite"), Some("budget"))
        );
    }
    #[test]
    fn ignores_questions_proposals_and_negations() {
        for t in [
            "Should we use Kafka?",
            "Maybe we'll do it",
            "We have not decided",
            "lunch was good",
        ] {
            assert_eq!(detect(&u(t)), None, "{t}");
        }
    }
}
