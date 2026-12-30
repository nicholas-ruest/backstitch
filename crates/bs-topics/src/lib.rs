//! Topic context. Invariant: every claim belongs to exactly one topic; explicit tags win.
use bs_cues::Claim;
use bs_kernel::{content_words, UtteranceId};
use std::collections::{BTreeMap, BTreeSet};

fn root(p: &mut [usize], mut i: usize) -> usize {
    while p[i] != i {
        p[i] = p[p[i]];
        i = p[i];
    }
    i
}

fn words(c: &Claim) -> BTreeSet<String> {
    content_words(&c.text).into_iter().collect()
}

/// Untagged claims link when one replaces words of the other, or word overlap is at least 1/4.
fn linked(a: &Claim, b: &Claim) -> bool {
    let (wa, wb) = (words(a), words(b));
    let names = |c: &Claim, w: &BTreeSet<String>| {
        c.replaces
            .as_ref()
            .is_some_and(|p| content_words(p).iter().any(|x| w.contains(x)))
    };
    if names(a, &wb) || names(b, &wa) {
        return true;
    }
    let both = wa.intersection(&wb).count();
    both > 0 && both * 4 >= wa.union(&wb).count()
}

/// Assign a topic name to each claim, honouring user overrides.
pub fn assign(claims: &[Claim], overrides: &BTreeMap<UtteranceId, String>) -> Vec<String> {
    let fixed: Vec<Option<String>> = claims
        .iter()
        .map(|c| overrides.get(&c.id).cloned().or_else(|| c.tag.clone()))
        .collect();
    let mut parent: Vec<usize> = (0..claims.len()).collect();
    for i in 0..claims.len() {
        for j in 0..i {
            if fixed[i].is_none() && fixed[j].is_none() && linked(&claims[i], &claims[j]) {
                let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                parent[a.max(b)] = a.min(b);
            }
        }
    }
    let mut names: Vec<String> = Vec::with_capacity(claims.len());
    for i in 0..claims.len() {
        if let Some(t) = &fixed[i] {
            names.push(t.clone());
            continue;
        }
        let r = root(&mut parent, i);
        // An untagged group adopts a tagged topic it links to, if exactly one does.
        let mut adopt: BTreeSet<&String> = BTreeSet::new();
        for j in 0..claims.len() {
            if root(&mut parent, j) != r {
                continue;
            }
            for (k, tag) in fixed.iter().enumerate() {
                if let Some(tag) = tag {
                    if linked(&claims[j], &claims[k]) {
                        adopt.insert(tag);
                    }
                }
            }
        }
        if adopt.len() == 1 {
            names.extend(adopt.into_iter().next().cloned());
        } else {
            let label = words(&claims[r])
                .into_iter()
                .max_by_key(|w| (w.len(), w.clone()))
                .unwrap_or_else(|| claims[r].id.to_string());
            names.push(label);
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;
    fn c(line: u32, text: &str, tag: Option<&str>, replaces: Option<&str>) -> Claim {
        Claim {
            id: UtteranceId { source: 0, line },
            act: bs_cues::Act::Decide,
            text: text.into(),
            tag: tag.map(Into::into),
            replaces: replaces.map(Into::into),
            relies_on: None,
        }
    }
    #[test]
    fn replacement_links_to_tagged_topic() {
        let claims = [
            c(1, "use sqlite", Some("db"), None),
            c(2, "postgres instead of sqlite", None, Some("sqlite")),
            c(3, "ship friday", None, None),
        ];
        let t = assign(&claims, &BTreeMap::new());
        assert_eq!(t[0], "db");
        assert_eq!(t[1], "db");
        assert_ne!(t[2], "db");
    }
    #[test]
    fn override_wins() {
        let claims = [c(1, "use sqlite", Some("db"), None)];
        let o = BTreeMap::from([(claims[0].id, "storage".to_string())]);
        assert_eq!(assign(&claims, &o), vec!["storage"]);
    }
}
