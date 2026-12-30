//! Timeline: parses the time prefixes handoffs actually contain. No time zones are guessed.
//! RFC 3339 stamps with an explicit offset, as chat exports write them, are converted to UTC by
//! AWS `aws-smithy-types`.
use aws_smithy_types::date_time::{DateTime, Format};

/// Added to offset-stated instants so they never compare with unzoned local times. A multiple of
/// 1440, so the displayed clock is unchanged.
const INSTANT: i64 = 1440 * 1_000_000_000;

/// Marked UTC minutes for an RFC 3339 instant that states its offset.
fn instant(s: &str) -> Option<i64> {
    // Accept `T11:00Z` as well as `T11:00:00Z`.
    let mut s = s.to_string();
    if let Some(t) = s.find('T') {
        let zone = s[t..].find(['Z', '+', '-']).map(|z| t + z);
        if let Some(z) = zone.filter(|z| z - t == 6) {
            s.insert_str(z, ":00");
        }
    }
    let s = s.as_str();
    let t = DateTime::from_str(s, Format::DateTimeWithOffset).ok()?;
    // Clock-only values live below one day, so instants from 1970-01-01 itself are refused.
    let minutes = t.secs().div_euclid(60);
    (minutes >= 1440).then_some(INSTANT + minutes)
}

/// Days from 1970-01-01 for a civil date (proleptic Gregorian).
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

fn clock(s: &str) -> Option<i64> {
    let mut it = s.split(':');
    let h: i64 = it.next()?.parse().ok()?;
    let m: i64 = it.next().filter(|m| m.len() == 2)?.parse().ok()?;
    let rest = it.next().map_or(Some(0.0), |x| x.parse::<f64>().ok())?;
    (it.next().is_none() && (0..24).contains(&h) && (0..60).contains(&m) && rest < 60.0)
        .then_some(h * 60 + m)
}

fn date(s: &str) -> Option<i64> {
    let p: Vec<&str> = s.split('-').collect();
    if p.len() != 3 || p[0].len() != 4 {
        return None;
    }
    let (y, m, d) = (p[0].parse().ok()?, p[1].parse().ok()?, p[2].parse().ok()?);
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let max = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 28 + i64::from(leap),
        _ => return None,
    };
    (1..=max).contains(&d).then(|| days(y, m, d) * 1440)
}

/// Split a leading `[time]`, `YYYY-MM-DD[ HH:MM]` or `HH:MM` prefix from a line.
pub fn split_time(line: &str) -> (Option<i64>, &str) {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix('[') {
        if let Some((inside, after)) = rest.split_once(']') {
            let (t, left) = split_time(inside);
            if t.is_some() && left.is_empty() {
                return (t, after.trim_start());
            }
        }
        return (None, line);
    }
    let (first, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let rest = rest.trim_start();
    if let Some(at) = instant(first) {
        return (Some(at), rest);
    }
    if let Some(day) = date(first) {
        let (second, after) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        if second.ends_with('Z') || second.contains('+') {
            if let Some(at) = instant(&format!("{first}T{second}")) {
                return (Some(at), after.trim_start());
            }
        }
        let (second, after) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        return match clock(second) {
            Some(c) => (Some(day + c), after.trim_start()),
            None => (Some(day), rest),
        };
    }
    match clock(first) {
        Some(c) => (Some(c), rest),
        None => (None, line),
    }
}

/// Whether two times order two lines. Clock-only times say nothing across files (the day is
/// unknown); a bare date says nothing about another time on the same day.
pub fn comparable(a: i64, b: i64, same_source: bool) -> bool {
    if (a >= INSTANT) != (b >= INSTANT) {
        return false;
    }
    match (a < 1440, b < 1440) {
        (true, true) => same_source,
        (false, false) => a / 1440 != b / 1440 || (a % 1440 != 0 && b % 1440 != 0),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_forms() {
        assert_eq!(split_time("10:05 Ana: hi"), (Some(605), "Ana: hi"));
        assert_eq!(split_time("[09:00] x"), (Some(540), "x"));
        assert_eq!(split_time("1970-01-02 00:01 y"), (Some(1441), "y"));
        assert_eq!(split_time("[db] choose"), (None, "[db] choose"));
    }
    #[test]
    fn offsets_are_converted_and_bad_instants_rejected() {
        let a = split_time("2026-03-02T10:00:00+02:00 x").0;
        assert_eq!(a, split_time("2026-03-02T08:00:00Z x").0);
        assert!(a.is_some());
        assert_eq!(a, split_time("2026-03-02 08:00Z x").0);
        assert_eq!(split_time("2026-03-02 10:00:00+02:00 x"), (a, "x"));
        let local = split_time("2026-03-02 08:00 x").0;
        assert!(!comparable(a.unwrap_or(0), local.unwrap_or(0), true));
        assert_eq!(split_time("2026-13-02T08:00:00Z x").0, None);
        assert_eq!(split_time("2026-03-02T08:00:00 x").0, None);
    }
    #[test]
    fn rejects_impossible_values_and_mixed_scales() {
        assert_eq!(split_time("25:00 x").0, None);
        assert_eq!(split_time("2026-02-30 x").0, None);
        assert!(!comparable(600, 30_000_000, true));
        assert!(!comparable(600, 660, false));
        let day = split_time("2026-03-02 x").0.unwrap_or(0);
        assert!(!comparable(day, day + 540, false));
    }
}
