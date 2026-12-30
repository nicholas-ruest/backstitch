//! Evaluation context. Synthetic episodes only; see docs/preregistration.md.
use bs_engine::{analyze, Decision};
use bs_source::{Kind, Source};
use bs_status::Status;
use serde::Serialize;

struct Rng(u64);
impl Rng {
    fn next(&mut self, m: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % m
    }
}

const TECH: [&str; 8] = [
    "sqlite",
    "postgres",
    "firestore",
    "dynamo",
    "redis",
    "cassandra",
    "duckdb",
    "mongo",
];

/// One generated episode and its true latest choice.
pub struct Episode {
    /// Chat log and shuffled notes.
    pub sources: Vec<Source>,
    /// Name of the true latest choice.
    pub latest: &'static str,
    /// All choices in true order.
    pub chain: Vec<&'static str>,
}

/// Generate a chain of 2..=4 replacements. The chat drops messages and timestamps;
/// the notes recap the decisions in a shuffled order.
pub fn episode(seed: u64) -> Episode {
    let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut pool = TECH.to_vec();
    let chain: Vec<&'static str> = (0..2 + r.next(3))
        .map(|_| pool.remove(r.next(pool.len() as u64) as usize))
        .collect();
    let lines: Vec<String> = chain
        .iter()
        .enumerate()
        .map(|(i, t)| {
            if i > 0 && r.next(10) < 7 {
                format!("[db] switch to {t} instead of {}", chain[i - 1])
            } else {
                format!("[db] decided {t}")
            }
        })
        .collect();
    let mut chat = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if r.next(10) < 7 {
            chat.push(if r.next(10) < 5 {
                format!("{:02}:00 Ana: {l}", 9 + i)
            } else {
                format!("Ana: {l}")
            });
        }
    }
    let mut notes = lines;
    for i in (1..notes.len()).rev() {
        notes.swap(i, r.next(i as u64 + 1) as usize);
    }
    let mut sources = vec![Source {
        name: "notes".into(),
        kind: Kind::Notes,
        content: notes.join("\n"),
    }];
    if !chat.is_empty() {
        sources.push(Source {
            name: "chat".into(),
            kind: Kind::Chat,
            content: chat.join("\n"),
        });
    }
    Episode {
        sources,
        latest: chain[chain.len() - 1],
        chain,
    }
}

/// The technology a decision line chooses.
fn chosen(text: &str) -> Option<&'static str> {
    let head = text.split(" instead of ").next().unwrap_or(text);
    TECH.into_iter().find(|t| head.contains(t))
}

/// Aggregate scores.
#[derive(Debug, Serialize)]
pub struct Report {
    /// Episodes.
    pub episodes: u32,
    /// Latest correct, handoff as written.
    pub written_order: u32,
    /// Latest correct, timestamp sort.
    pub timestamp_order: u32,
    /// Latest correct, candidate.
    pub candidate: u32,
    /// Episodes where the candidate asserted a current choice.
    pub asserted: u32,
    /// Asserted and wrong.
    pub asserted_wrong: u32,
}

impl Report {
    /// Preregistered threshold.
    pub fn passes(&self) -> bool {
        let best = self.written_order.max(self.timestamp_order);
        f64::from(self.candidate) - f64::from(best) >= 0.10 * f64::from(self.episodes)
            && f64::from(self.asserted_wrong) <= 0.05 * f64::from(self.asserted)
    }
}

/// Run a seed range.
pub fn run(seeds: std::ops::RangeInclusive<u64>) -> Result<Report, bs_kernel::Error> {
    let mut out = Report {
        episodes: 0,
        written_order: 0,
        timestamp_order: 0,
        candidate: 0,
        asserted: 0,
        asserted_wrong: 0,
    };
    for seed in seeds {
        let e = episode(seed);
        let a = analyze(&e.sources, &[])?;
        out.episodes += 1;
        let mut written: Vec<&Decision> = a.decisions.iter().collect();
        written.sort_by_key(|d| d.id);
        out.written_order +=
            u32::from(written.last().and_then(|d| chosen(&d.text)) == Some(e.latest));
        // Timestamp sort over lines that carry a time; with none, the written order stands.
        let time = |d: &Decision| {
            let line = e.sources[usize::from(d.id.source)]
                .content
                .lines()
                .nth(d.id.line as usize - 1)
                .unwrap_or("");
            bs_timeline_hour(line)
        };
        let timed = written
            .iter()
            .filter_map(|d| time(d).map(|t| (t, *d)))
            .max_by_key(|x| x.0);
        let by_time = timed.map(|x| x.1).or_else(|| written.last().copied());
        out.timestamp_order += u32::from(by_time.and_then(|d| chosen(&d.text)) == Some(e.latest));
        let mut picks: Vec<&str> = a
            .decisions
            .iter()
            .filter(|d| d.status == Status::Current)
            .filter_map(|d| chosen(&d.text))
            .collect();
        picks.sort_unstable();
        picks.dedup();
        if let [only] = picks.as_slice() {
            out.asserted += 1;
            out.candidate += u32::from(*only == e.latest);
            out.asserted_wrong += u32::from(*only != e.latest);
        }
    }
    Ok(out)
}

/// Question counts for the probe benchmark.
#[derive(Debug, Default, Serialize)]
pub struct ProbeReport {
    /// Episodes.
    pub episodes: u32,
    /// Questions asked by probe-and-prune.
    pub candidate: u32,
    /// Champion tournament over all decisions.
    pub tournament: u32,
    /// Champion tournament over decisions the evidence has not already superseded.
    pub pruned_tournament: u32,
    /// Every pair the evidence leaves unordered.
    pub unordered_pairs: u32,
    /// Episodes settled on the true latest choice.
    pub correct: u32,
}

impl ProbeReport {
    /// Preregistered threshold (docs/preregistration-probe.md).
    pub fn passes(&self) -> bool {
        self.correct == self.episodes
            && u64::from(self.candidate) * 10 <= u64::from(self.pruned_tournament) * 7
    }
}

/// Settle every episode by asking an oracle that knows the true chain.
pub fn run_probe(seeds: std::ops::RangeInclusive<u64>) -> Result<ProbeReport, bs_kernel::Error> {
    let mut out = ProbeReport::default();
    for seed in seeds {
        let e = episode(seed);
        let first = analyze(&e.sources, &[])?;
        let n = u32::try_from(first.decisions.len()).unwrap_or(u32::MAX);
        out.episodes += 1;
        out.tournament += n.saturating_sub(1);
        let open = first
            .decisions
            .iter()
            .filter(|d| d.status == Status::Contested)
            .count();
        out.pruned_tournament += u32::try_from(open.saturating_sub(1)).unwrap_or(u32::MAX);
        for (i, a) in first.decisions.iter().enumerate() {
            for (j, b) in first.decisions.iter().enumerate().skip(i + 1) {
                let ordered = first.constraints.iter().any(|c| {
                    c.reason != bs_evidence::Reason::NotesOrder
                        && ((c.before == i && c.after == j) || (c.before == j && c.after == i))
                });
                out.unordered_pairs += u32::from(a.topic == b.topic && !ordered);
            }
        }
        let truth = |d: &Decision| e.chain.iter().position(|t| chosen(&d.text) == Some(t));
        let mut log = Vec::new();
        let mut a = first;
        while let Some(p) = bs_probe::probe(&a).into_iter().next() {
            let at = |id| a.decisions.iter().find(|d| d.id == id).and_then(truth);
            let (before, after) = if at(p.first) < at(p.second) {
                (p.first, p.second)
            } else {
                (p.second, p.first)
            };
            log.push(bs_edit::Command::Pin { before, after });
            out.candidate += 1;
            a = analyze(&e.sources, &log)?;
        }
        let current: Vec<_> = a
            .decisions
            .iter()
            .filter(|d| d.status == Status::Current)
            .collect();
        out.correct += u32::from(current.len() == 1 && chosen(&current[0].text) == Some(e.latest));
    }
    Ok(out)
}

fn bs_timeline_hour(line: &str) -> Option<u32> {
    line.split_once(':').and_then(|(h, _)| h.parse().ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generator_is_deterministic() {
        assert_eq!(episode(5).sources, episode(5).sources);
        assert_ne!(episode(5).sources, episode(6).sources);
    }
    #[test]
    fn selection_split_runs() {
        assert_eq!(run(1..=20).unwrap().episodes, 20);
    }
}
