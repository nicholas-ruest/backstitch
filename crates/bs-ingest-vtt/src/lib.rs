//! Anti-corruption layer for WebVTT transcripts.
use bs_kernel::{Error, Utterance, UtteranceId};

fn cue_minutes(s: &str) -> Option<i64> {
    let parts: Vec<&str> = s.trim().split(':').collect();
    let (h, m) = match parts.as_slice() {
        [h, m, _] => (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?),
        [m, _] => (0, m.parse::<i64>().ok()?),
        _ => return None,
    };
    let total = h.checked_mul(60)?.checked_add(m)?;
    (0..1440).contains(&total).then_some(total)
}

fn voice(line: &str) -> (Option<String>, String) {
    if let Some(rest) = line.strip_prefix("<v ") {
        if let Some((name, text)) = rest.split_once('>') {
            return (
                Some(name.trim().to_string()),
                text.replace("</v>", "").trim().to_string(),
            );
        }
    }
    (None, line.to_string())
}

/// Parse cues. Line numbers refer to the text line in the file.
/// Cue times are offsets within one recording, not wall clock time, so they are
/// not exposed as `at`; transcript order carries the ordering evidence instead.
pub fn parse(source: u16, content: &str) -> Result<Vec<Utterance>, Error> {
    let content = content.trim_start_matches('\u{feff}');
    if !content.starts_with("WEBVTT") {
        return Err(Error::Malformed(
            "transcript does not start with WEBVTT".into(),
        ));
    }
    let mut out = Vec::new();
    let mut in_cue = false;
    let mut last = 0;
    for (i, raw) in content.lines().enumerate().skip(1) {
        let line = raw.trim();
        if let Some((start, _)) = line.split_once("-->") {
            let start = cue_minutes(start)
                .ok_or_else(|| Error::Malformed(format!("bad cue time on line {}", i + 1)))?;
            if start < last {
                return Err(Error::Malformed(format!(
                    "cue times go backwards on line {}",
                    i + 1
                )));
            }
            last = start;
            in_cue = true;
        } else if line.is_empty() {
            in_cue = false;
        } else if in_cue {
            let (speaker, text) = voice(line);
            let line_no =
                u32::try_from(i + 1).map_err(|_| Error::TooLarge("transcript lines".into()))?;
            out.push(Utterance {
                id: UtteranceId {
                    source,
                    line: line_no,
                },
                speaker,
                at: None,
                text,
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_voices() {
        let u = parse(
            0,
            "WEBVTT\n\n00:00:01.000 --> 00:00:04.000\n<v Ana>We decided on SQLite</v>\n",
        )
        .unwrap();
        assert_eq!(u[0].speaker.as_deref(), Some("Ana"));
        assert_eq!(u[0].id.line, 4);
    }
    #[test]
    fn rejects_missing_header_and_backwards_time() {
        assert!(parse(0, "hello").is_err());
        assert!(parse(
            0,
            "WEBVTT\n\n10:00.0 --> 10:01.0\na\n\n01:00.0 --> 01:01.0\nb"
        )
        .is_err());
    }
}
