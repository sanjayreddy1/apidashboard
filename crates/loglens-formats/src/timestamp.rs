use chrono::{DateTime, Datelike, NaiveDateTime, TimeZone, Utc};

/// Parse a timestamp string into UTC epoch milliseconds.
///
/// Supports RFC 3339 / ISO 8601, common HTTP log timestamps, syslog RFC 3164,
/// nginx error log timestamps, and numeric Unix epochs (s, ms, us, ns).
pub fn parse_timestamp_ms(input: &str) -> Option<i64> {
    let s = input.trim();
    if s.is_empty() {
        return None;
    }

    // Fast path: RFC 3339 / ISO 8601 with timezone
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Some(dt.timestamp_millis());
    }

    // Numeric Unix epoch (seconds, millis, micros, nanos)
    if s.bytes().all(|b| b.is_ascii_digit()) {
        if let Ok(val) = s.parse::<i64>() {
            return match s.len() {
                10 => Some(val * 1000),
                13 => Some(val),
                16 => Some(val / 1000),
                19 => Some(val / 1_000_000),
                _ => None,
            };
        }
    }

    // Float Unix epoch (e.g. 1733140000.123)
    if let Some((sec_part, frac_part)) = s.split_once('.') {
        if sec_part.len() == 10
            && sec_part.bytes().all(|b| b.is_ascii_digit())
            && !frac_part.is_empty()
            && frac_part.bytes().all(|b| b.is_ascii_digit())
        {
            if let Ok(secs) = sec_part.parse::<i64>() {
                let padded = format!("{frac_part:0<3}");
                let millis = padded[..3].parse::<i64>().unwrap_or(0);
                return Some(secs * 1000 + millis);
            }
        }
    }

    // Common Log Format: 02/Dec/2026:17:26:07 +0000
    if let Ok(dt) = DateTime::parse_from_str(s, "%d/%b/%Y:%H:%M:%S %z") {
        return Some(dt.timestamp_millis());
    }

    // ISO-like formats with space or comma milliseconds, without timezone (assumed UTC)
    const NAIVE_FORMATS: &[&str] = &[
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S,%3f",
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S",
        "%Y/%m/%d %H:%M:%S",
    ];
    for fmt in NAIVE_FORMATS {
        if let Ok(ndt) = NaiveDateTime::parse_from_str(s, fmt) {
            return Some(Utc.from_utc_datetime(&ndt).timestamp_millis());
        }
    }

    // Syslog RFC 3164: "Dec  2 17:26:07" or "Dec 02 17:26:07"
    let year = Utc::now().year();
    let with_year = format!("{year} {s}");
    if let Ok(ndt) = NaiveDateTime::parse_from_str(&with_year, "%Y %b %e %H:%M:%S") {
        return Some(Utc.from_utc_datetime(&ndt).timestamp_millis());
    }
    if let Ok(ndt) = NaiveDateTime::parse_from_str(&with_year, "%Y %b %d %H:%M:%S") {
        return Some(Utc.from_utc_datetime(&ndt).timestamp_millis());
    }

    None
}

/// Extract a leading timestamp prefix from a plain text line, returning `(timestamp_ms, remainder)`.
pub fn extract_leading_timestamp(line: &str) -> (Option<i64>, &str) {
    let trimmed = line.trim_start();
    // Try bracketed timestamp like [2026-12-02T17:26:07Z] or [2026-12-02 17:26:07]
    if let Some(after_open) = trimmed.strip_prefix('[') {
        if let Some(close_idx) = after_open.find(']') {
            let candidate = &after_open[..close_idx];
            if let Some(ts) = parse_timestamp_ms(candidate) {
                let rest = after_open[close_idx + 1..].trim_start();
                return (Some(ts), rest);
            }
        }
    }

    // Try first token (e.g. RFC3339)
    if let Some((first, rest)) = trimmed.split_once(char::is_whitespace) {
        if let Some(ts) = parse_timestamp_ms(first) {
            return (Some(ts), rest.trim_start());
        }
    }

    // Try first two tokens (e.g. "2026-12-02 17:26:07.123")
    let mut parts = trimmed.splitn(3, ' ');
    if let (Some(a), Some(b), rest) = (parts.next(), parts.next(), parts.next().unwrap_or("")) {
        let two = format!("{a} {b}");
        if let Some(ts) = parse_timestamp_ms(&two) {
            return (Some(ts), rest.trim_start());
        }
    }

    (None, trimmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rfc3339() {
        let ts = parse_timestamp_ms("2026-12-02T12:00:00Z").unwrap();
        assert_eq!(ts, 1_796_212_800_000);
    }

    #[test]
    fn parses_clf_timestamp() {
        let ts = parse_timestamp_ms("02/Dec/2026:12:00:00 +0000").unwrap();
        assert_eq!(ts, 1_796_212_800_000);
    }

    #[test]
    fn parses_unix_epochs() {
        assert_eq!(parse_timestamp_ms("1796212800"), Some(1_796_212_800_000));
        assert_eq!(parse_timestamp_ms("1796212800123"), Some(1_796_212_800_123));
    }
}
