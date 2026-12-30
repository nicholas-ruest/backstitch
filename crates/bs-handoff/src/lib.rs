//! Publishing context: renders the reconstruction as Markdown. Every line cites its source.
//! Source text is data: Markdown control characters are escaped.
use bs_engine::{Analysis, Decision};
use bs_gaps::Finding;
use bs_status::Status;

fn esc(s: &str) -> String {
    s.chars()
        .flat_map(|c| {
            if "\\`*_[]<>#|!".contains(c) {
                vec!['\\', c]
            } else {
                vec![c]
            }
        })
        .collect()
}

fn cite(d: &Decision) -> String {
    d.mentions
        .iter()
        .map(|m| format!("{} line {}", esc(&m.source), m.id.line))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Render the handoff.
pub fn render(a: &Analysis) -> String {
    let mut out = String::from("# Decision handoff\n\n## Current decisions\n\n");
    for d in a.decisions.iter().filter(|d| d.status == Status::Current) {
        out.push_str(&format!(
            "- **{}**: {} ({})\n",
            esc(&d.topic),
            esc(&d.text),
            cite(d)
        ));
    }
    out.push_str("\n## Needs confirmation\n\n");
    for f in &a.findings {
        let line = match f {
            Finding::Missing { at, phrase } => format!(
                "{at} refers to \"{}\", which no source records.",
                esc(phrase)
            ),
            Finding::Unordered { topic, candidates } => format!(
                "{}: latest decision is undetermined among {}.",
                esc(topic),
                candidates
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Finding::Stale { at, relies_on } => {
                format!("{at} relies on {relies_on}, which was later replaced.")
            }
            Finding::Circular { at, other } => format!("{at} and {other} rely on each other."),
            Finding::Unanchored { at } => {
                format!("{at} changes something, but does not say what it replaces.")
            }
            Finding::Oversized { topic } => {
                format!("{} has too many decisions to order exactly.", esc(topic))
            }
        };
        out.push_str(&format!("- {line}\n"));
    }
    out.push_str("\n## History\n\n");
    for d in &a.decisions {
        let mark = if d.certain {
            ""
        } else {
            " (order unconfirmed)"
        };
        out.push_str(&format!(
            "{}. {} [{}]: {} ({}){mark}\n",
            d.position + 1,
            esc(&d.topic),
            format!("{:?}", d.status).to_lowercase(),
            esc(&d.text),
            cite(d)
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escapes_source_markup() {
        assert_eq!(esc("<img> [x](y)"), "\\<img\\> \\[x\\](y)");
        assert!(render(&Analysis {
            decisions: vec![],
            constraints: vec![],
            passages: vec![],
            findings: vec![]
        })
        .contains("## History"));
    }
}
