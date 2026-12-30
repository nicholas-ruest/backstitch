//! Reading-model context: decides what the reader sees beside each line and along each thread.
//! The browser only renders these strings and indices.
use bs_engine::Analysis;
use bs_evidence::Reason;
use bs_gaps::Finding;
use bs_kernel::UtteranceId;
use bs_status::Status;
use serde::{Deserialize, Serialize};

/// A note in the margin of one passage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Margin {
    /// Passage.
    pub id: UtteranceId,
    /// Decision index.
    pub decision: usize,
    /// Short note.
    pub note: String,
    /// Status driving the mark style.
    pub status: Status,
}

/// One step along a thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    /// Decision index.
    pub decision: usize,
    /// How it relates to the step before, in words. Empty for the first.
    pub link: String,
    /// False when the order is a guess.
    pub certain: bool,
}

/// A topic thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Thread {
    /// Topic.
    pub topic: String,
    /// One-line standing of the thread.
    pub standing: String,
    /// Steps, earliest first.
    pub steps: Vec<Step>,
}

/// Something the reader should settle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    /// Sentence shown.
    pub text: String,
    /// Decision to open.
    pub decision: Option<usize>,
    /// Phrase with no record, when the fix is to supply it.
    pub missing: Option<String>,
}

/// The next question that can change a current decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settle {
    /// Topic.
    pub topic: String,
    /// One candidate, as a decision index.
    pub first: usize,
    /// The other.
    pub second: usize,
    /// Answers left in this topic.
    pub remaining: usize,
}

/// The whole reading model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reading {
    /// Margin notes.
    pub margins: Vec<Margin>,
    /// Threads.
    pub threads: Vec<Thread>,
    /// Which-came-later questions, one per unsettled topic.
    pub settle: Vec<Settle>,
    /// Other open questions.
    pub questions: Vec<Question>,
}

fn because(r: Option<Reason>, certain: bool) -> &'static str {
    if !certain {
        return match r {
            Some(Reason::NotesOrder) => "placed here only because the notes list it later",
            _ => "order not established",
        };
    }
    match r {
        Some(Reason::UserPin) => "after, because you said so",
        Some(Reason::Replacement) => "replaces the one above",
        Some(Reason::Reliance) => "relies on the one above",
        Some(Reason::Timestamp) => "later by timestamp",
        Some(Reason::ArrivalOrder) => "said later in the conversation",
        _ => "later, through other evidence",
    }
}

/// Build the reading model.
pub fn reading(a: &Analysis) -> Reading {
    let mut margins = Vec::new();
    let mut threads: Vec<Thread> = Vec::new();
    for (i, d) in a.decisions.iter().enumerate() {
        let note = match d.status {
            Status::Current => format!("Current {} decision", d.topic),
            Status::Superseded => "Later replaced".to_string(),
            Status::Contested => "May or may not be current".to_string(),
        };
        margins.extend(d.mentions.iter().map(|m| Margin {
            id: m.id,
            decision: i,
            note: note.clone(),
            status: d.status,
        }));
        if threads.last().is_none_or(|t| t.topic != d.topic) {
            threads.push(Thread {
                topic: d.topic.clone(),
                standing: "Latest decision unconfirmed".into(),
                steps: Vec::new(),
            });
        }
        let Some(t) = threads.last_mut() else {
            continue;
        };
        if d.status == Status::Current {
            t.standing = "Settled".into();
        }
        let link = if d.position == 0 {
            String::new()
        } else {
            let reason = a
                .constraints
                .iter()
                .filter(|c| c.after == i && c.before + 1 == i)
                .map(|c| c.reason)
                .max();
            because(reason, d.certain).to_string()
        };
        t.steps.push(Step {
            decision: i,
            link,
            certain: d.certain,
        });
    }
    let find = |id: &UtteranceId| a.decisions.iter().position(|d| d.id == *id);
    let quote = |id: &UtteranceId| {
        find(id).map_or_else(|| id.to_string(), |i| format!("“{}”", a.decisions[i].text))
    };
    let settle = bs_probe::probe(a)
        .into_iter()
        .filter_map(|p| {
            Some(Settle {
                first: find(&p.first)?,
                second: find(&p.second)?,
                topic: p.topic,
                remaining: p.remaining,
            })
        })
        .collect();
    let questions = a
        .findings
        .iter()
        // Unordered topics are asked as settle questions instead.
        .filter(|f| !matches!(f, Finding::Unordered { .. }))
        .map(|f| match f {
            Finding::Missing { at, phrase } => Question {
                text: format!(
                    "{} mentions “{phrase}”, but no source records that decision.",
                    quote(at)
                ),
                decision: find(at),
                missing: Some(phrase.clone()),
            },
            Finding::Unordered { topic, candidates } => Question {
                text: format!("Which {topic} decision came last? The sources do not say."),
                decision: candidates.first().and_then(find),
                missing: None,
            },
            Finding::Stale { at, relies_on } => Question {
                text: format!(
                    "{} rests on {}, which was later replaced. Still right?",
                    quote(at),
                    quote(relies_on)
                ),
                decision: find(at),
                missing: None,
            },
            Finding::Circular { at, other } => Question {
                text: format!(
                    "{} and {} each say they depend on the other.",
                    quote(at),
                    quote(other)
                ),
                decision: find(at),
                missing: None,
            },
            Finding::Unanchored { at } => Question {
                text: format!(
                    "{} changes something. Which earlier decision does it replace?",
                    quote(at)
                ),
                decision: find(at),
                missing: None,
            },
            Finding::Oversized { topic } => Question {
                text: format!("The {topic} thread is too long to order reliably."),
                decision: None,
                missing: None,
            },
        })
        .collect();
    Reading {
        margins,
        threads,
        settle,
        questions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bs_source::{Kind, Source};
    #[test]
    fn margins_threads_and_questions_agree() {
        let s = vec![Source { name: "c".into(), kind: Kind::Chat, content: "[db] decided sqlite\n[db] switch to postgres instead of sqlite\n[ui] decided dark mode given the brand decision".into() }];
        let r = reading(&bs_engine::analyze(&s, &[]).unwrap());
        assert_eq!(
            r.threads
                .iter()
                .map(|t| t.topic.as_str())
                .collect::<Vec<_>>(),
            vec!["db", "ui"]
        );
        assert_eq!(r.threads[0].steps[1].link, "replaces the one above");
        assert_eq!(r.threads[0].standing, "Settled");
        assert_eq!(r.margins.len(), 3);
        assert_eq!(r.questions[0].missing.as_deref(), Some("brand"));
    }
}
