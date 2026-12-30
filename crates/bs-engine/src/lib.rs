//! Application service: a pure function from sources and corrections to an analysis.
use bs_cues::{Act, Claim};
use bs_edit::{Command, Corrections};
use bs_evidence::{Constraint, Sources};
use bs_kernel::{Error, Origin, Utterance, UtteranceId, MAX_UTTERANCES};
use bs_source::{Kind, Source};
use bs_status::Status;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Source index used for lines the user supplied.
pub const USER_SOURCE: u16 = u16::MAX;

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

fn extract(utterances: &mut BTreeMap<UtteranceId, Utterance>, c: &Corrections) -> Result<Vec<Claim>, Error> {
    for id in c.dismissed.iter().chain(c.topics.keys()).chain(c.pins.iter().flat_map(|(a, b)| [a, b])) {
        if id.source != USER_SOURCE && !utterances.contains_key(id) {
            return Err(Error::Unknown(format!("line {id}")));
        }
    }
    let mut claims: Vec<Claim> = utterances.values().filter_map(bs_cues::detect).filter(|x| !c.dismissed.contains(&x.id)).collect();
    for (n, (text, topic)) in c.supplied.iter().enumerate() {
        let line = u32::try_from(n + 1).map_err(|_| Error::TooLarge("supplied".into()))?;
        let id = UtteranceId { source: USER_SOURCE, line };
        let u = Utterance { id, speaker: Some("You".into()), at: None, text: text.clone() };
        // The user's statement is a decision whether or not it uses a cue phrase.
        let mut claim = bs_cues::detect(&u).unwrap_or(Claim { id, act: Act::Decide, text: text.clone(), tag: None, replaces: None, relies_on: None });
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
    let topics = bs_topics::assign(&claims, &corrections.topics);
    let refs = bs_reference::resolve(&claims, &topics);
    let sequential: Vec<bool> = sources.iter().map(|s| matches!(s.kind, Kind::Chat | Kind::Vtt)).collect();
    let constraints = bs_evidence::collect(&claims, &refs, &Sources { utterances: &utterances, sequential: &sequential }, &corrections.pins);
    let ids: Vec<UtteranceId> = claims.iter().map(|c| c.id).collect();
    let mut findings = bs_gaps::missing(&refs, &ids);

    let mut statuses = vec![Status::Contested; claims.len()];
    let mut placed: Vec<(usize, usize, bool)> = Vec::new(); // (claim, position, certain)
    for topic in topics.iter().cloned().collect::<BTreeSet<_>>() {
        let members: Vec<usize> = (0..claims.len()).filter(|&i| topics[i] == topic).collect();
        let local: BTreeMap<usize, usize> = members.iter().enumerate().map(|(l, &g)| (g, l)).collect();
        let edges: Vec<(usize, usize, u32)> = constraints.iter().filter_map(|c| Some((*local.get(&c.before)?, *local.get(&c.after)?, c.reason.weight()))).collect();
        let solution = bs_order::solve(members.len(), &edges);
        if !solution.exact {
            findings.push(bs_gaps::Finding::Oversized { topic: topic.clone() });
        }
        let projected = bs_status::project(&solution);
        for (l, &g) in members.iter().enumerate() {
            statuses[g] = projected[l];
        }
        let candidates: Vec<UtteranceId> = members.iter().enumerate().filter(|(l, _)| projected[*l] == Status::Contested).map(|(_, &g)| ids[g]).collect();
        if !candidates.is_empty() {
            findings.push(bs_gaps::Finding::Unordered { topic: topic.clone(), candidates });
        }
        for (pos, &l) in solution.order.iter().enumerate() {
            let certain = pos == 0 || solution.certain[solution.order[pos - 1]][l];
            placed.push((members[l], pos, certain));
        }
    }

    let graph = bs_graph::build(claims.len(), &refs);
    findings.extend(graph.cycles.iter().map(|&(a, b)| bs_gaps::Finding::Circular { at: ids[a], other: ids[b] }));
    findings.extend(bs_gaps::stale(&statuses, &ids, |i| graph.dependents(i)));

    let decisions = placed
        .iter()
        .map(|&(i, position, certain)| {
            let c = &claims[i];
            let user = c.id.source == USER_SOURCE;
            Decision {
                id: c.id,
                source: if user { "Added by you".into() } else { sources[usize::from(c.id.source)].name.clone() },
                speaker: utterances.get(&c.id).and_then(|u| u.speaker.clone()),
                text: c.text.clone(),
                topic: topics[i].clone(),
                act: c.act,
                origin: if user { Origin::User } else { Origin::Observed },
                status: statuses[i],
                position,
                certain,
            }
        })
        .collect();
    let remap: BTreeMap<usize, usize> = placed.iter().enumerate().map(|(n, p)| (p.0, n)).collect();
    let constraints = constraints.into_iter().map(|c| Constraint { before: remap[&c.before], after: remap[&c.after], reason: c.reason }).collect();
    Ok(Analysis { decisions, constraints, findings })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn src(kind: Kind, content: &str) -> Source {
        Source { name: format!("{kind:?}"), kind, content: content.into() }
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
        let current: Vec<_> = a.decisions.iter().filter(|d| d.topic == "db" && d.status == Status::Current).collect();
        assert!(current.iter().all(|d| d.text.contains("Postgres")));
        assert_eq!(a, analyze(&demo(), &[]).unwrap());
    }
    #[test]
    fn unknown_line_in_correction_is_rejected() {
        let id = UtteranceId { source: 0, line: 99 };
        assert!(matches!(analyze(&demo(), &[Command::Dismiss { id }]), Err(Error::Unknown(_))));
    }
    #[test]
    fn supplying_a_missing_decision_clears_the_finding() {
        let s = vec![src(Kind::Notes, "Decided: use R2 given the budget decision")];
        let missing = |a: &Analysis| a.findings.iter().any(|f| matches!(f, bs_gaps::Finding::Missing { .. }));
        assert!(missing(&analyze(&s, &[]).unwrap()));
        let fixed = analyze(&s, &[Command::Supply { text: "budget capped at $40".into(), topic: "budget".into() }]).unwrap();
        assert!(!missing(&fixed));
    }
}
