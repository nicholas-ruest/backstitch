//! Corroboration context. A recap in notes and the message in chat are one decision with two
//! citations. A choice that returns after a different one in the same source is *not* merged.
use bs_cues::Claim;
use bs_kernel::content_words;
use std::collections::BTreeSet;

fn key(c: &Claim, text: &str) -> BTreeSet<String> {
    const FILLER: &[&str] = &[
        "switch",
        "switching",
        "going",
        "final",
        "approved",
        "moving",
        "move",
        "are",
        "cancel",
        "scrap",
        "revert",
    ];
    let mut drop: BTreeSet<String> = FILLER.iter().map(|s| (*s).to_string()).collect();
    for p in [&c.replaces, &c.relies_on].into_iter().flatten() {
        drop.extend(content_words(p));
    }
    let mut out: BTreeSet<String> = content_words(text)
        .into_iter()
        .filter(|w| !drop.contains(w) && w != "replaces" && w != "replace")
        .collect();
    if out.is_empty() {
        // "cancel the offsite": the rejected thing is all there is.
        out = content_words(text).into_iter().collect();
    }
    // Numbers and negation change the meaning, so they are part of the key.
    out.extend(
        text.split(|ch: char| !ch.is_ascii_digit())
            .filter(|n| !n.is_empty())
            .map(|n| format!("#{n}")),
    );
    let lower = text.to_lowercase().replace('’', "'");
    if lower.contains("n't")
        || lower
            .split(|ch: char| !ch.is_alphabetic())
            .any(|w| matches!(w, "not" | "no" | "never"))
    {
        out.insert("!negated".into());
    }
    out
}

/// What a claim chooses: its words minus what it rejects or relies on, plus numbers and negation.
pub fn choice(c: &Claim) -> BTreeSet<String> {
    key(c, &c.text)
}

fn lead(c: &Claim) -> BTreeSet<String> {
    key(c, c.text.split_once(". ").map_or(c.text.as_str(), |x| x.0))
}

/// Same words, or one claim is exactly the other followed by commentary.
pub fn restates(a: &Claim, b: &Claim) -> bool {
    let (x, y) = (choice(a), choice(b));
    !x.is_empty() && (x == y || x == lead(b) || lead(a) == y)
}

/// Partition claim indices into decisions. Each group is non-empty and in claim order.
/// `sequential[s]` says whether source `s` preserves arrival order.
pub fn group(claims: &[Claim], topics: &[String], sequential: &[bool]) -> Vec<Vec<usize>> {
    let same = |i: usize, j: usize| topics[i] == topics[j] && restates(&claims[i], &claims[j]);
    let in_order = |s: u16| sequential.get(usize::from(s)).copied().unwrap_or(false);
    let other = |i: usize, m: usize| m != i && topics[m] == topics[i] && !same(m, i);
    // True when the evidence cannot tell a recap of choice `i` from a return to it.
    let returns = |i: usize| {
        let mine: Vec<usize> = (0..claims.len())
            .filter(|&a| a == i || same(a, i))
            .collect();
        mine.iter().any(|&a| {
            (0..claims.len()).filter(|&m| other(i, m) && claims[m].id.source == claims[a].id.source && claims[a].id < claims[m].id).any(|m| {
                // Said again after something else in the same source.
                mine.iter().any(|&b| claims[b].id.source == claims[a].id.source && claims[m].id < claims[b].id)
                    // Or another source says this but knows nothing of what replaced it.
                    || (in_order(claims[a].id.source)
                        && mine.iter().any(|&b| {
                            claims[b].id.source != claims[a].id.source && !(0..claims.len()).any(|n| claims[n].id.source == claims[b].id.source && same(n, m))
                        }))
            })
        })
    };
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for i in 0..claims.len() {
        match groups.iter_mut().find(|g| same(g[0], i) && !returns(i)) {
            Some(g) => g.push(i),
            None => groups.push(vec![i]),
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use bs_kernel::{Utterance, UtteranceId};
    fn c(source: u16, line: u32, t: &str) -> Claim {
        bs_cues::detect(&Utterance {
            id: UtteranceId { source, line },
            speaker: None,
            at: None,
            text: t.into(),
        })
        .unwrap()
    }
    #[test]
    fn recap_merges_across_sources() {
        let claims = [
            c(0, 1, "Decided: use postgres"),
            c(1, 1, "Switch to postgres instead of sqlite"),
        ];
        // "use" is a stop word, so both choose {postgres}.
        assert_eq!(
            group(&claims, &["db".into(), "db".into()], &[false, true]),
            vec![vec![0, 1]]
        );
    }
    #[test]
    fn later_sentences_are_commentary() {
        let claims = [
            c(0, 1, "Switching to live updates. Editors cannot wait."),
            c(1, 1, "Switching to live updates."),
        ];
        assert_eq!(
            group(&claims, &["i".into(), "i".into()], &[true, true]).len(),
            1
        );
    }
    #[test]
    fn a_return_to_an_old_choice_stays_separate() {
        let claims = [
            c(0, 1, "Decided sqlite"),
            c(0, 2, "Decided postgres"),
            c(0, 3, "Decided sqlite"),
        ];
        let t = vec!["db".to_string(); 3];
        assert_eq!(group(&claims, &t, &[true]).len(), 3);
    }
}
