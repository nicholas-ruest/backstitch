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
