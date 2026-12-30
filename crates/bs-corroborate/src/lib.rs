//! Corroboration context. A recap in notes and the message in chat are one decision with two
//! citations. A choice that returns after a different one in the same source is *not* merged.
use bs_cues::Claim;
use bs_kernel::content_words;
use std::collections::BTreeSet;

/// What a claim chooses: the words of its first sentence minus what it rejects or relies on and filler verbs.
pub fn choice(c: &Claim) -> BTreeSet<String> {
    const FILLER: &[&str] = &[
        "switch",
        "switching",
        "going",
        "final",
        "approved",
        "moving",
        "move",
        "are",
    ];
    let mut drop: BTreeSet<String> = FILLER.iter().map(|s| (*s).to_string()).collect();
    for p in [&c.replaces, &c.relies_on].into_iter().flatten() {
        drop.extend(content_words(p));
    }
    let first = c.text.split_once(". ").map_or(c.text.as_str(), |x| x.0);
    content_words(first)
        .into_iter()
        .filter(|w| !drop.contains(w) && w != "replaces" && w != "replace")
        .collect()
}

/// Partition claim indices into decisions. Each group is non-empty and in claim order.
pub fn group(claims: &[Claim], topics: &[String]) -> Vec<Vec<usize>> {
    let choices: Vec<BTreeSet<String>> = claims.iter().map(choice).collect();
    let same = |i: usize, j: usize| {
        topics[i] == topics[j] && !choices[i].is_empty() && choices[i] == choices[j]
    };
    // True when some source says this, then something else, then this again.
    let returns = |i: usize| {
        (0..claims.len())
            .filter(|&a| a == i || same(a, i))
            .any(|a| {
                (0..claims.len())
                    .filter(|&b| same(b, i) || b == i)
                    .any(|b| {
                        claims[a].id.source == claims[b].id.source
                            && (0..claims.len()).any(|m| {
                                topics[m] == topics[i]
                                    && !same(m, i)
                                    && m != i
                                    && claims[m].id.source == claims[a].id.source
                                    && claims[a].id < claims[m].id
                                    && claims[m].id < claims[b].id
                            })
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
            group(&claims, &["db".into(), "db".into()]),
            vec![vec![0, 1]]
        );
    }
    #[test]
    fn later_sentences_are_commentary() {
        let claims = [
            c(0, 1, "Switching to live updates. Editors cannot wait."),
            c(1, 1, "Switching to live updates."),
        ];
        assert_eq!(group(&claims, &["i".into(), "i".into()]).len(), 1);
    }
    #[test]
    fn a_return_to_an_old_choice_stays_separate() {
        let claims = [
            c(0, 1, "Decided sqlite"),
            c(0, 2, "Decided postgres"),
            c(0, 3, "Decided sqlite"),
        ];
        let t = vec!["db".to_string(); 3];
        assert_eq!(group(&claims, &t).len(), 3);
    }
}
