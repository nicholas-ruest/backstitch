//! Anti-corruption layer for plain notes and chat exports.
use bs_kernel::{Utterance, UtteranceId};
use bs_timeline::split_time;

fn split_speaker(text: &str) -> (Option<String>, &str) {
    // `decision:` and `[topic]` style prefixes are content, not speakers.
    const NOT_NAMES: &[&str] = &[
        "decision",
        "decided",
        "action",
        "note",
        "todo",
        "update",
        "agreed",
        "reverted",
        "final",
        "approved",
        "confirmed",
        "resolution",
        "outcome",
        "revert",
    ];
    match text.split_once(": ") {
        Some((n, rest))
            if n.len() <= 24
                && n.split_whitespace().count() <= 2
                && n.chars().next().is_some_and(char::is_uppercase)
                && n.chars().all(|c| c.is_alphabetic() || c == ' ' || c == '-')
                && !NOT_NAMES.contains(&n.to_lowercase().as_str()) =>
        {
            (Some(n.to_string()), rest)
        }
        _ => (None, text),
    }
}

/// Parse lines; blank lines and headings are skipped but keep their line numbers.
pub fn parse(source: u16, content: &str) -> Vec<Utterance> {
    content
        .lines()
        .enumerate()
        .filter_map(|(i, raw)| {
            let line = raw.trim().trim_start_matches(['-', '*', '•']).trim_start();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            let (at, rest) = split_time(line);
            let (speaker, text) = split_speaker(rest);
            let line_no = u32::try_from(i + 1).ok()?;
            (!text.is_empty()).then(|| Utterance {
                id: UtteranceId {
                    source,
                    line: line_no,
                },
                speaker,
                at,
                text: text.to_string(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_line_numbers_and_speakers() {
        let u = parse(1, "# Title\n\n- 10:00 Ana: ship it\n* Decision: use Rust");
        assert_eq!(u.len(), 2);
        assert_eq!(
            (u[0].id.line, u[0].speaker.as_deref(), u[0].at),
            (3, Some("Ana"), Some(600))
        );
        assert_eq!(u[1].speaker, None);
        assert_eq!(u[1].text, "Decision: use Rust");
    }
}
