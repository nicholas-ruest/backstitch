//! Application service: a pure function from sources and corrections to an analysis.
use bs_cues::{Act, Claim};
use bs_edit::{Command, Corrections};
use bs_evidence::Reason;
use bs_evidence::{Constraint, Sources};
use bs_kernel::{Error, Origin, Utterance, UtteranceId, MAX_UTTERANCES};
use bs_source::{Kind, Source};
use bs_status::Status;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Source index used for lines the user supplied.
pub const USER_SOURCE: u16 = u16::MAX;

/// One place a decision is stated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mention {
    /// Line.
    pub id: UtteranceId,
    /// Source name.
    pub source: String,
    /// Speaker.
    pub speaker: Option<String>,
    /// Text as written there.
    pub text: String,
}

/// A decision with its provenance and standing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    /// Source line.
    pub id: UtteranceId,
    /// Source name.
    pub source: String,
    /// Speaker.
    pub speaker: Option<String>,
    /// Text.
    pub text: String,
    /// Topic.
    pub topic: String,
    /// Commit or revision.
    pub act: Act,
    /// Observed or user-supplied.
    pub origin: Origin,
    /// Standing.
    pub status: Status,
    /// Every line that states it, representative first.
    pub mentions: Vec<Mention>,
    /// Zero-based position in the topic's reconstructed order.
    pub position: usize,
    /// True when the previous position is certain (always true at position 0).
    pub certain: bool,
}

/// Analysis result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Analysis {
    /// Decisions, grouped by topic and ordered within it.
    pub decisions: Vec<Decision>,
    /// Evidence, with indices into `decisions`.
    pub constraints: Vec<Constraint>,
    /// Every parsed line, in source order, for reading.
    pub passages: Vec<Utterance>,
    /// Problems to act on.
    pub findings: Vec<bs_gaps::Finding>,
}

fn ingest(sources: &[Source]) -> Result<BTreeMap<UtteranceId, Utterance>, Error> {
    let mut all = BTreeMap::new();
    for (i, s) in sources.iter().enumerate() {
        let i = u16::try_from(i).map_err(|_| Error::TooLarge("sources".into()))?;
        let lines = match s.kind {
            Kind::Notes | Kind::Chat => bs_ingest_text::parse(i, &s.content),
            Kind::Vtt => bs_ingest_vtt::parse(i, &s.content)?,
            Kind::Html => bs_ingest_html::parse(i, &s.content)?,
        };
        all.extend(lines.into_iter().map(|u| (u.id, u)));
        if all.len() > MAX_UTTERANCES {
            return Err(Error::TooLarge(format!("more than {MAX_UTTERANCES} lines")));
        }
    }
    Ok(all)
}

fn extract(
    utterances: &mut BTreeMap<UtteranceId, Utterance>,
    c: &Corrections,
) -> Result<Vec<Claim>, Error> {
    for id in c
        .dismissed
        .iter()
        .chain(c.topics.keys())
        .chain(c.marked.keys())
        .chain(c.pins.iter().flat_map(|(a, b)| [a, b]))
    {
        if id.source != USER_SOURCE && !utterances.contains_key(id) {
            return Err(Error::Unknown(format!("line {id}")));
        }
    }
    let mut claims: Vec<Claim> = utterances.values().filter_map(bs_cues::detect).collect();
    // Dismissing one mention dismisses the recap of it too.
    let gone: Vec<Claim> = claims
        .iter()
        .filter(|x| c.dismissed.contains(&x.id))
        .cloned()
        .collect();
    claims.retain(|x| {
        !c.dismissed.contains(&x.id)
            && !gone
                .iter()
                .any(|g| g.tag == x.tag && bs_corroborate::restates(g, x))
    });
    for (id, topic) in &c.marked {
        if let Some(u) = utterances.get(id) {
            claims.retain(|x| x.id != *id);
            let mut claim = bs_cues::assert(u);
            claim.tag = Some(topic.clone());
            claims.push(claim);
        }
    }
    claims.sort_by_key(|x| x.id);
    for (n, (text, topic)) in c.supplied.iter().enumerate() {
        let line = u32::try_from(n + 1).map_err(|_| Error::TooLarge("supplied".into()))?;
        let id = UtteranceId {
            source: USER_SOURCE,
            line,
        };
        let u = Utterance {
            id,
            speaker: Some("You".into()),
            at: None,
            text: text.clone(),
        };
        // The user's statement is a decision whether or not it uses a cue phrase.
        let mut claim = bs_cues::assert(&u);
        claim.tag = Some(topic.clone());
        utterances.insert(id, u);
        if !c.dismissed.contains(&id) {
            claims.push(claim);
        }
    }
    if claims.len() > 200 {
        return Err(Error::TooLarge("more than 200 decisions".into()));
    }
    Ok(claims)
}

/// Run the whole reconstruction. Deterministic for identical inputs.
pub fn analyze(sources: &[Source], log: &[Command]) -> Result<Analysis, Error> {
    let corrections = bs_edit::replay(log)?;
    let mut utterances = ingest(sources)?;
    let claims = extract(&mut utterances, &corrections)?;
    // Moving one mention moves every mention of the same choice.
    let mut overrides = corrections.topics.clone();
    let before = bs_topics::assign(&claims, &BTreeMap::new());
    for (id, topic) in &corrections.topics {
        if let Some(i) = claims.iter().position(|x| x.id == *id) {
            for (j, x) in claims.iter().enumerate() {
                if before[j] == before[i] && bs_corroborate::restates(x, &claims[i]) {
                    overrides.entry(x.id).or_insert_with(|| topic.clone());
                }
            }
        }
    }
    let topics = bs_topics::assign(&claims, &overrides);
    let refs = bs_reference::resolve(&claims, &topics);
    let sequential: Vec<bool> = sources
        .iter()
        .map(|s| matches!(s.kind, Kind::Chat | Kind::Vtt))
        .collect();
    let raw = bs_evidence::collect(
        &claims,
        &refs,
        &Sources {
            utterances: &utterances,
            sequential: &sequential,
        },
        &corrections.pins,
    );
    let groups = bs_corroborate::group(&claims, &topics, &sequential);
    let mut owner = vec![0; claims.len()];
    for (g, members) in groups.iter().enumerate() {
        for &m in members {
            owner[m] = g;
        }
    }
    let constraints: BTreeSet<(usize, usize, Reason)> = raw
        .iter()
        .map(|c| (owner[c.before], owner[c.after], c.reason))
        .filter(|c| c.0 != c.1)
        .collect();
    // The representative is the mention whose source preserves arrival order, when one exists.
    let lead: Vec<usize> = groups
        .iter()
        .map(|g| {
            *g.iter()
                .find(|&&m| {
                    sequential
                        .get(usize::from(claims[m].id.source))
                        .copied()
                        .unwrap_or(false)
                })
                .unwrap_or(&g[0])
        })
        .collect();
    let gtopic: Vec<String> = groups.iter().map(|g| topics[g[0]].clone()).collect();
    let ids: Vec<UtteranceId> = lead.iter().map(|&m| claims[m].id).collect();
    let grefs: Vec<bs_reference::Reference> = refs
        .iter()
        .map(|r| bs_reference::Reference {
            from: owner[r.from],
            to: r.to.map(|t| owner[t]),
            ..r.clone()
        })
        .filter(|r| r.to != Some(r.from))
        .collect();
    let mut findings = bs_gaps::missing(&grefs, &ids);
    findings.dedup();

    let mut statuses = vec![Status::Contested; groups.len()];
    let mut placed: Vec<(usize, usize, bool)> = Vec::new(); // (decision, position, certain)
    for topic in gtopic.iter().cloned().collect::<BTreeSet<_>>() {
        let members: Vec<usize> = (0..groups.len()).filter(|&i| gtopic[i] == topic).collect();
        let local: BTreeMap<usize, usize> =
            members.iter().enumerate().map(|(l, &g)| (g, l)).collect();
        let edges = |strong_only: bool| -> Vec<(usize, usize, u32)> {
            constraints
                .iter()
                .filter(|c| !(strong_only && c.2 == Reason::NotesOrder))
                // Strong evidence is scaled so note order can only break ties (ADR-0013).
                .filter_map(|c| {
                    Some((
                        *local.get(&c.0)?,
                        *local.get(&c.1)?,
                        if c.2 == Reason::NotesOrder {
                            1
                        } else {
                            c.2.weight() * 1_000
                        },
                    ))
                })
                .collect()
        };
        let mut solution = bs_order::solve(members.len(), &edges(false));
        solution.certain = bs_order::solve(members.len(), &edges(true)).certain;
        if !solution.exact {
            findings.push(bs_gaps::Finding::Oversized {
                topic: topic.clone(),
            });
        }
        let projected = bs_status::project(&solution);
        for (l, &g) in members.iter().enumerate() {
            statuses[g] = projected[l];
        }
        let candidates: Vec<UtteranceId> = members
            .iter()
            .enumerate()
            .filter(|(l, _)| projected[*l] == Status::Contested)
            .map(|(_, &g)| ids[g])
            .collect();
        if !candidates.is_empty() {
            findings.push(bs_gaps::Finding::Unordered {
                topic: topic.clone(),
                candidates,
            });
        }
        for (pos, &l) in solution.order.iter().enumerate() {
            let certain = pos == 0 || solution.certain[solution.order[pos - 1]][l];
            placed.push((members[l], pos, certain));
        }
    }

    for (g, members) in groups.iter().enumerate() {
        let alone = gtopic.iter().filter(|t| **t == gtopic[g]).count() == 1;
        let changes = members.iter().any(|&m| {
            let c = &claims[m];
            c.tag.is_none()
                && c.replaces.is_none()
                && (c.act == Act::Revise || c.text.to_lowercase().contains("switch"))
        });
        if alone && changes {
            findings.push(bs_gaps::Finding::Unanchored { at: ids[g] });
        }
    }

    // A phrase such as "the index decision" may match old and new records. It relies on the
    // old one only when no live record matches it (ADR-0016).
    let live =
        |r: &bs_reference::Reference| r.to.is_some_and(|t| statuses[t] != Status::Superseded);
    let reliance: Vec<bs_reference::Reference> = grefs
        .iter()
        .filter(|r| {
            live(r)
                || !grefs.iter().any(|o| {
                    o.from == r.from && o.phrase == r.phrase && o.relation == r.relation && live(o)
                })
        })
        .cloned()
        .collect();
    let graph = bs_graph::build(groups.len(), &reliance);
    findings.extend(
        graph
            .cycles
            .iter()
            .map(|&(a, b)| bs_gaps::Finding::Circular {
                at: ids[a],
                other: ids[b],
            }),
    );
    findings.extend(bs_gaps::stale(&statuses, &ids, |i| graph.dependents(i)));

    let name = |id: UtteranceId| {
        if id.source == USER_SOURCE {
            "Added by you".to_string()
        } else {
            sources[usize::from(id.source)].name.clone()
        }
    };
    let mention = |m: usize| {
        let c = &claims[m];
        Mention {
            id: c.id,
            source: name(c.id),
            speaker: utterances.get(&c.id).and_then(|u| u.speaker.clone()),
            text: c.text.clone(),
        }
    };
    let decisions = placed
        .iter()
        .map(|&(g, position, certain)| {
            let c = &claims[lead[g]];
            let mut mentions = vec![mention(lead[g])];
            mentions.extend(
                groups[g]
                    .iter()
                    .filter(|&&m| m != lead[g])
                    .map(|&m| mention(m)),
            );
            Decision {
                id: c.id,
                source: name(c.id),
                speaker: mentions[0].speaker.clone(),
                text: c.text.clone(),
                topic: gtopic[g].clone(),
                act: if groups[g].iter().any(|&m| claims[m].act == Act::Revise) {
                    Act::Revise
                } else {
                    Act::Decide
                },
                origin: if c.id.source == USER_SOURCE || corrections.marked.contains_key(&c.id) {
                    Origin::User
                } else {
                    Origin::Observed
                },
                status: statuses[g],
                mentions,
                position,
                certain,
            }
        })
        .collect();
    let remap: BTreeMap<usize, usize> = placed.iter().enumerate().map(|(n, p)| (p.0, n)).collect();
    let constraints = constraints
        .into_iter()
        .map(|c| Constraint {
            before: remap[&c.0],
            after: remap[&c.1],
            reason: c.2,
        })
        .collect();
    let passages = utterances.into_values().collect();
    Ok(Analysis {
        decisions,
        constraints,
        passages,
        findings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn src(kind: Kind, content: &str) -> Source {
        Source {
            name: format!("{kind:?}"),
            kind,
            content: content.into(),
        }
    }
    fn demo() -> Vec<Source> {
        vec![
            src(Kind::Notes, "- [db] Decision: we will use Postgres instead of SQLite\n- [db] Decided: use SQLite for storage\n- [api] Agreed: REST gateway after the db decision"),
            src(Kind::Chat, "09:00 Ana: [db] decided SQLite\n11:00 Ben: [db] going with Postgres instead of SQLite"),
        ]
    }
    #[test]
    fn recovers_misordered_notes() {
        let a = analyze(&demo(), &[]).unwrap();
        let current: Vec<_> = a
            .decisions
            .iter()
            .filter(|d| d.topic == "db" && d.status == Status::Current)
            .collect();
        assert_eq!(current.len(), 1);
        assert!(current[0].text.contains("Postgres"));
        assert_eq!(current[0].mentions.len(), 2);
        assert_eq!(a, analyze(&demo(), &[]).unwrap());
    }
    #[test]
    fn unknown_line_in_correction_is_rejected() {
        let id = UtteranceId {
            source: 0,
            line: 99,
        };
        assert!(matches!(
            analyze(&demo(), &[Command::Dismiss { id }]),
            Err(Error::Unknown(_))
        ));
    }
    #[test]
    fn supplying_a_missing_decision_clears_the_finding() {
        let s = vec![src(
            Kind::Notes,
            "Decided: use R2 given the budget decision",
        )];
        let missing = |a: &Analysis| {
            a.findings
                .iter()
                .any(|f| matches!(f, bs_gaps::Finding::Missing { .. }))
        };
        assert!(missing(&analyze(&s, &[]).unwrap()));
        let fixed = analyze(
            &s,
            &[Command::Supply {
                text: "budget capped at $40".into(),
                topic: "budget".into(),
            }],
        )
        .unwrap();
        assert!(!missing(&fixed));
    }
    #[test]
    fn dismiss_and_move_cover_every_mention() {
        let a = analyze(&demo(), &[]).unwrap();
        let d = a.decisions.iter().find(|d| d.mentions.len() == 2).unwrap();
        let gone = analyze(&demo(), &[Command::Dismiss { id: d.id }]).unwrap();
        assert_eq!(gone.decisions.len(), a.decisions.len() - 1);
        let moved = analyze(
            &demo(),
            &[Command::Topic {
                id: d.id,
                topic: "storage".into(),
            }],
        )
        .unwrap();
        assert!(moved
            .decisions
            .iter()
            .any(|x| x.topic == "storage" && x.mentions.len() == 2));
    }
    #[test]
    fn stale_needs_every_match_to_be_replaced() {
        let chat = |third: &str| {
            vec![src(Kind::Chat, &format!("[i] decided nightly builds\n[i] switch to live builds instead of nightly\n{third}"))]
        };
        let stale = |s: &[Source]| {
            analyze(s, &[])
                .unwrap()
                .findings
                .iter()
                .any(|f| matches!(f, bs_gaps::Finding::Stale { .. }))
        };
        assert!(!stale(&chat(
            "[o] decided on-call rota after the i decision"
        )));
        assert!(stale(&chat(
            "[o] decided on-call rota after the nightly builds decision"
        )));
    }
}
