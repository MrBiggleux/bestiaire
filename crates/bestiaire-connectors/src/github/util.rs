//! Lecture des réponses JSON de GitHub : textes, listes, dates.

use serde_json::Value;

/// Secondes depuis l'époque Unix (UTC), comme `UnixTime` de Gitsune.
pub type UnixTime = i64;

pub(crate) fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

/// Éléments `nodes` d'une connexion GraphQL.
pub(crate) fn nodes(value: &Value) -> impl Iterator<Item = &Value> {
    value["nodes"].as_array().into_iter().flatten()
}

/// Éléments d'une liste JSON (vide si ce n'en est pas une).
pub(crate) fn array(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

/// Date RFC 3339 de GitHub (`2026-10-01T10:00:00Z`, fractions et décalage admis) → secondes
/// Unix ; 0 si elle est absente ou illisible (comme Gitsune).
pub(crate) fn parse_time(value: &Value) -> UnixTime {
    value.as_str().and_then(rfc3339).unwrap_or(0)
}

/// `AAAA-MM-JJTHH:MM:SS[.fff](Z|±HH:MM)` → secondes Unix.
pub(crate) fn rfc3339(s: &str) -> Option<UnixTime> {
    let s = s.trim();
    let number = |range: std::ops::Range<usize>| -> Option<i64> {
        let part = s.get(range)?;
        part.bytes().all(|b| b.is_ascii_digit()).then(|| part.parse().ok())?
    };
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let (hour, minute, second) = (number(11..13)?, number(14..16)?, number(17..19)?);
    if s.get(4..5)? != "-" || s.get(7..8)? != "-" || !matches!(s.get(10..11)?, "T" | "t" | " ") {
        return None;
    }
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    // Fractions de seconde ignorées, puis le fuseau.
    let rest = s[19..].trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
    let offset = match rest {
        "Z" | "z" => 0,
        _ => {
            let sign = match rest.get(0..1)? {
                "+" => 1,
                "-" => -1,
                _ => return None,
            };
            let (h, m) = rest[1..].split_once(':')?;
            sign * (h.parse::<i64>().ok()? * 3600 + m.parse::<i64>().ok()? * 60)
        }
    };
    Some(days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second - offset)
}

/// Jours depuis le 1er janvier 1970 (algorithme de Howard Hinnant, calendrier grégorien).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(rfc3339("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(rfc3339("2026-10-01T10:00:00Z"), Some(1_790_848_800));
        assert_eq!(rfc3339("2026-10-01T12:00:00+02:00"), Some(1_790_848_800));
        assert_eq!(rfc3339("2026-10-01T10:00:00.123Z"), Some(1_790_848_800));
        assert_eq!(rfc3339("2000-02-29T00:00:00Z"), Some(951_782_400));
        assert_eq!(rfc3339("2026-13-01T00:00:00Z"), None);
        assert_eq!(rfc3339("hier"), None);
        assert_eq!(parse_time(&Value::Null), 0);
    }
}
