//! Reference context: a phrase such as "the hosting decision" must point at a recorded claim,
//! otherwise the decision it names is missing from the handoff.
use bs_cues::Claim;
use bs_kernel::content_words;
use serde::{Deserialize, Serialize};

/// Why the reference exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Relation {
    /// The source claim replaces the target.
    Replaces,
    /// The source claim relies on the target.
    ReliesOn,
}

/// A resolved or dangling reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reference {
    /// Index of the referring claim.
    pub from: usize,
    /// Index of the referred claim, `None` when no record exists.
    pub to: Option<usize>,
    /// Phrase used.
    pub phrase: String,
    /// Relation.
    pub relation: Relation,
}

fn matches(claims: &[Claim], topics: &[String], from: usize, phrase: &str) -> Vec<usize> {
    let wanted = content_words(phrase);
    if wanted.is_empty() {
        return Vec::new();
    }
    (0..claims.len())
        .filter(|&i| i != from)
        .filter(|&i| {
            // A claim that itself rejects the phrase is not the record of choosing it.
            let rejects = claims[i].replaces.as_ref().is_some_and(|r| {
                let r = content_words(r);
                !r.is_empty() && r.iter().all(|w| wanted.contains(w))
            });
            let have = content_words(&claims[i].text);
            !rejects
                && (wanted.iter().all(|w| have.contains(w)) || {
                    let topic = content_words(&topics[i]);
                    !topic.is_empty() && topic.iter().all(|w| wanted.contains(w))
                })
        })
        .collect()
}

/// Resolve every replacement and reliance phrase. All matching records are returned.
pub fn resolve(claims: &[Claim], topics: &[String]) -> Vec<Reference> {
    let mut out = Vec::new();
    for (from, c) in claims.iter().enumerate() {
        for (phrase, relation) in [
            (&c.replaces, Relation::Replaces),
            (&c.relies_on, Relation::ReliesOn),
        ] {
            let Some(phrase) = phrase else { continue };
            let found = matches(claims, topics, from, phrase);
            if found.is_empty() {
                out.push(Reference {
                    from,
                    to: None,
                    phrase: phrase.clone(),
                    relation,
                });
            }
            out.extend(found.into_iter().map(|to| Reference {
                from,
                to: Some(to),
                phrase: phrase.clone(),
                relation,
            }));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bs_cues::detect;
    use bs_kernel::{Utterance, UtteranceId};
    fn c(line: u32, t: &str) -> Claim {
        detect(&Utterance {
            id: UtteranceId { source: 0, line },
            speaker: None,
            at: None,
            text: t.into(),
        })
        .unwrap()
    }
    #[test]
    fn dangling_reference_is_reported() {
        let claims = [c(1, "Decided: use R2 after the budget decision")];
        let r = resolve(&claims, &["storage".into()]);
        assert_eq!(r[0].to, None);
    }
    #[test]
    fn resolves_to_original_choice() {
        let claims = [
            c(1, "Decided: use sqlite"),
            c(2, "Going with postgres instead of sqlite"),
        ];
        let r = resolve(&claims, &["db".into(), "db".into()]);
        assert_eq!(r[0].to, Some(0));
    }
}
