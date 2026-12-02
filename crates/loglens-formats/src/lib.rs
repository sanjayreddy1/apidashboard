pub mod custom;
pub mod timestamp;

use custom::CustomFormatRegistry;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use timestamp::{extract_leading_timestamp, parse_timestamp_ms};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
    Unknown,
}

impl LogLevel {
    pub fn from_str_loose(s: &str) -> Self {
        let norm = s.trim().to_ascii_uppercase();
        match norm.as_str() {
            "TRACE" | "TRC" | "FINEST" | "FINER" => Self::Trace,
            "DEBUG" | "DBG" | "FINE" | "7" => Self::Debug,
            "INFO" | "INF" | "INFORMATION" | "NOTICE" | "6" | "5" => Self::Info,
            "WARN" | "WARNING" | "WRN" | "4" => Self::Warn,
            "ERROR" | "ERR" | "SEVERE" | "3" => Self::Error,
            "FATAL" | "CRIT" | "CRITICAL" | "EMERG" | "EMERGENCY" | "ALERT" | "PANIC" | "0"
            | "1" | "2" => Self::Fatal,
            _ => Self::Unknown,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Trace => "TRACE",
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
            Self::Fatal => "FATAL",
            Self::Unknown => "UNKNOWN",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogFormatKind {
    Json,
    Logfmt,
    Syslog,
    Nginx,
    Apache,
    Docker,
    Custom(String),
    Plain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedLogLine {
    pub format: LogFormatKind,
    pub timestamp_ms: Option<i64>,
    pub level: LogLevel,
    pub message: String,
    pub fields: BTreeMap<String, String>,
}

/// Parse a raw byte slice as a log line, decoding invalid UTF-8 lossily.
pub fn parse_line_bytes(bytes: &[u8], custom: Option<&CustomFormatRegistry>) -> ParsedLogLine {
    let lossy = String::from_utf8_lossy(bytes);
    let trimmed = lossy.trim_end_matches(&['\r', '\n'][..]);
    parse_line_str(trimmed, custom)
}

/// Parse a string log line using auto-detection and optional custom TOML formats.
pub fn parse_line_str(line: &str, custom: Option<&CustomFormatRegistry>) -> ParsedLogLine {
    if let Some(reg) = custom {
        if let Some(parsed) = reg.parse(line) {
            return parsed;
        }
    }

    let trimmed = line.trim_start();
    if trimmed.starts_with('{') {
        if let Some(parsed) = parse_docker_json_or_json(trimmed) {
            return parsed;
        }
    }

    if let Some(parsed) = parse_cri_k8s(trimmed) {
        return parsed;
    }

    if let Some(parsed) = parse_syslog(trimmed) {
        return parsed;
    }

    if let Some(parsed) = parse_http_access(trimmed) {
        return parsed;
    }

    if let Some(parsed) = parse_logfmt(trimmed) {
        return parsed;
    }

    parse_plain(trimmed)
}

/// Detect the dominant log format from a sample of raw lines.
pub fn detect_format(sample_lines: &[&[u8]], custom: Option<&CustomFormatRegistry>) -> LogFormatKind {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for raw in sample_lines.iter().take(64) {
        if raw.iter().all(|b| b.is_ascii_whitespace()) {
            continue;
        }
        let parsed = parse_line_bytes(raw, custom);
        let key = serde_json::to_string(&parsed.format).unwrap_or_else(|_| "\"plain\"".into());
        *counts.entry(key).or_insert(0) += 1;
    }

    counts
        .into_iter()
        .max_by_key(|(_, c)| *c)
        .and_then(|(k, _)| serde_json::from_str::<LogFormatKind>(&k).ok())
        .unwrap_or(LogFormatKind::Plain)
}

fn value_to_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        other => other.to_string(),
    }
}

fn parse_docker_json_or_json(line: &str) -> Option<ParsedLogLine> {
    let val: Value = serde_json::from_str(line).ok()?;
    let obj = val.as_object()?;

    // Docker json-file driver: {"log":"...\n","stream":"stdout","time":"..."}
    if obj.contains_key("log") && obj.contains_key("stream") && obj.contains_key("time") {
        let mut fields = BTreeMap::new();
        for (k, v) in obj {
            fields.insert(k.clone(), value_to_string(v));
        }
        let ts = obj.get("time").and_then(|v| v.as_str()).and_then(parse_timestamp_ms);
        let inner_log = obj.get("log").and_then(|v| v.as_str()).unwrap_or("").trim_end();
        let stream = obj.get("stream").and_then(|v| v.as_str()).unwrap_or("");
        let level = if stream == "stderr" {
            LogLevel::Error
        } else {
            detect_inline_level(inner_log)
        };
        return Some(ParsedLogLine {
            format: LogFormatKind::Docker,
            timestamp_ms: ts,
            level,
            message: inner_log.to_string(),
            fields,
        });
    }

    let mut fields = BTreeMap::new();
    for (k, v) in obj {
        fields.insert(k.clone(), value_to_string(v));
    }

    let timestamp_ms = ["timestamp", "ts", "time", "@timestamp", "datetime", "date"]
        .iter()
        .find_map(|k| obj.get(*k))
        .and_then(|v| match v {
            Value::String(s) => parse_timestamp_ms(s),
            Value::Number(n) => n.as_i64().map(|num| {
                if num < 10_000_000_000 {
                    num * 1000
                } else {
                    num
                }
            }),
            _ => None,
        });

    let level = ["level", "severity", "lvl", "loglevel", "log.level"]
        .iter()
        .find_map(|k| obj.get(*k))
        .and_then(|v| v.as_str())
        .map(LogLevel::from_str_loose)
        .unwrap_or(LogLevel::Unknown);

    let message = ["msg", "message", "log", "text", "event"]
        .iter()
        .find_map(|k| obj.get(*k))
        .map(value_to_string)
        .unwrap_or_else(|| line.to_string());

    Some(ParsedLogLine {
        format: LogFormatKind::Json,
        timestamp_ms,
        level,
        message,
        fields,
    })
}

fn parse_cri_k8s(line: &str) -> Option<ParsedLogLine> {
    // CRI format: 2026-12-02T12:00:00.123456Z stdout F message...
    let mut parts = line.splitn(4, ' ');
    let ts_str = parts.next()?;
    let stream = parts.next()?;
    let flag = parts.next()?;
    let msg = parts.next()?;

    if (stream == "stdout" || stream == "stderr") && (flag == "F" || flag == "P") {
        let timestamp_ms = parse_timestamp_ms(ts_str)?;
        let mut fields = BTreeMap::new();
        fields.insert("stream".to_string(), stream.to_string());
        fields.insert("flag".to_string(), flag.to_string());
        let level = if stream == "stderr" {
            LogLevel::Error
        } else {
            detect_inline_level(msg)
        };
        return Some(ParsedLogLine {
            format: LogFormatKind::Docker,
            timestamp_ms: Some(timestamp_ms),
            level,
            message: msg.to_string(),
            fields,
        });
    }
    None
}

fn parse_syslog(line: &str) -> Option<ParsedLogLine> {
    static RFC5424: OnceLock<Regex> = OnceLock::new();
    static RFC3164: OnceLock<Regex> = OnceLock::new();

    let re5424 = RFC5424.get_or_init(|| {
        Regex::new(r"^<(\d{1,3})>(\d+)\s+(\S+)\s+(\S+)\s+(\S+)\s+(\S+)\s+(\S+)\s+(.*)$").unwrap()
    });
    if let Some(caps) = re5424.captures(line) {
        let pri: u8 = caps[1].parse().ok()?;
        let sev = pri & 0x07;
        let mut fields = BTreeMap::new();
        fields.insert("pri".into(), caps[1].to_string());
        fields.insert("host".into(), caps[4].to_string());
        fields.insert("app".into(), caps[5].to_string());
        fields.insert("pid".into(), caps[6].to_string());
        let ts = parse_timestamp_ms(&caps[3]);
        return Some(ParsedLogLine {
            format: LogFormatKind::Syslog,
            timestamp_ms: ts,
            level: LogLevel::from_str_loose(&sev.to_string()),
            message: caps[8].to_string(),
            fields,
        });
    }

    let re3164 = RFC3164.get_or_init(|| {
        Regex::new(r"^(?:<(\d{1,3})>)?([A-Z][a-z]{2}\s+\d{1,2}\s+\d{2}:\d{2}:\d{2})\s+(\S+)\s+([^:\s]+)(?:\[(\d+)\])?:\s*(.*)$").unwrap()
    });
    if let Some(caps) = re3164.captures(line) {
        let mut fields = BTreeMap::new();
        fields.insert("host".into(), caps[3].to_string());
        fields.insert("app".into(), caps[4].to_string());
        if let Some(pid) = caps.get(5) {
            fields.insert("pid".into(), pid.as_str().to_string());
        }
        let level = caps
            .get(1)
            .and_then(|m| m.as_str().parse::<u8>().ok())
            .map(|pri| LogLevel::from_str_loose(&(pri & 0x07).to_string()))
            .unwrap_or_else(|| detect_inline_level(&caps[6]));

        return Some(ParsedLogLine {
            format: LogFormatKind::Syslog,
            timestamp_ms: parse_timestamp_ms(&caps[2]),
            level,
            message: caps[6].to_string(),
            fields,
        });
    }

    None
}

fn parse_http_access(line: &str) -> Option<ParsedLogLine> {
    static CLF_RE: OnceLock<Regex> = OnceLock::new();
    let re = CLF_RE.get_or_init(|| {
        Regex::new(
            r#"^(\S+)\s+(\S+)\s+(\S+)\s+\[([^\]]+)\]\s+"([^"]*)"\s+(\d{3})\s+(\S+)(?:\s+"([^"]*)"\s+"([^"]*)")?"#,
        )
        .unwrap()
    });
    let caps = re.captures(line)?;
    let status: u16 = caps[6].parse().ok()?;
    let mut fields = BTreeMap::new();
    fields.insert("ip".into(), caps[1].to_string());
    fields.insert("user".into(), caps[3].to_string());
    fields.insert("request".into(), caps[5].to_string());
    fields.insert("status".into(), caps[6].to_string());
    fields.insert("bytes".into(), caps[7].to_string());
    if let Some(referer) = caps.get(8) {
        fields.insert("referer".into(), referer.as_str().to_string());
    }
    if let Some(ua) = caps.get(9) {
        fields.insert("user_agent".into(), ua.as_str().to_string());
    }

    let level = if status >= 500 {
        LogLevel::Error
    } else if status >= 400 {
        LogLevel::Warn
    } else {
        LogLevel::Info
    };

    let format = if caps.get(8).is_some() {
        LogFormatKind::Nginx
    } else {
        LogFormatKind::Apache
    };

    Some(ParsedLogLine {
        format,
        timestamp_ms: parse_timestamp_ms(&caps[4]),
        level,
        message: format!("{} -> {}", &caps[5], status),
        fields,
    })
}

fn parse_logfmt(line: &str) -> Option<ParsedLogLine> {
    let mut fields = BTreeMap::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    let len = bytes.len();

    while i < len {
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len {
            break;
        }

        let key_start = i;
        while i < len && bytes[i] != b'=' && !bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len || bytes[i] != b'=' || i == key_start {
            return None;
        }
        let key = &line[key_start..i];
        i += 1; // skip '='

        let val = if i < len && bytes[i] == b'"' {
            i += 1;
            let mut out = String::new();
            let mut closed = false;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    out.push(bytes[i + 1] as char);
                    i += 2;
                } else if bytes[i] == b'"' {
                    i += 1;
                    closed = true;
                    break;
                } else {
                    // Handle multi-byte UTF-8 safely
                    let ch = line[i..].chars().next()?;
                    out.push(ch);
                    i += ch.len_utf8();
                }
            }
            if !closed {
                return None;
            }
            out
        } else {
            let val_start = i;
            while i < len && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            line[val_start..i].to_string()
        };

        fields.insert(key.to_string(), val);
    }

    if fields.len() < 2 {
        return None;
    }

    let timestamp_ms = ["ts", "time", "timestamp", "t"]
        .iter()
        .find_map(|k| fields.get(*k))
        .and_then(|s| parse_timestamp_ms(s));
    let level = ["level", "lvl", "severity"]
        .iter()
        .find_map(|k| fields.get(*k))
        .map(|s| LogLevel::from_str_loose(s))
        .unwrap_or(LogLevel::Unknown);
    let message = ["msg", "message", "err", "error"]
        .iter()
        .find_map(|k| fields.get(*k))
        .cloned()
        .unwrap_or_else(|| line.to_string());

    Some(ParsedLogLine {
        format: LogFormatKind::Logfmt,
        timestamp_ms,
        level,
        message,
        fields,
    })
}

fn parse_plain(line: &str) -> ParsedLogLine {
    let (timestamp_ms, rest) = extract_leading_timestamp(line);
    let level = detect_inline_level(rest);
    ParsedLogLine {
        format: LogFormatKind::Plain,
        timestamp_ms,
        level,
        message: rest.to_string(),
        fields: BTreeMap::new(),
    }
}

fn detect_inline_level(s: &str) -> LogLevel {
    for token in s.split(|c: char| c.is_ascii_whitespace() || matches!(c, '[' | ']' | ':' | '|')).take(6) {
        if token.is_empty() {
            continue;
        }
        let lvl = LogLevel::from_str_loose(token);
        if lvl != LogLevel::Unknown {
            return lvl;
        }
    }
    LogLevel::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn parses_json_line() {
        let raw = br#"{"ts":"2026-12-02T12:00:00Z","level":"error","msg":"db timeout","service":"auth"}"#;
        let parsed = parse_line_bytes(raw, None);
        assert_eq!(parsed.format, LogFormatKind::Json);
        assert_eq!(parsed.level, LogLevel::Error);
        assert_eq!(parsed.message, "db timeout");
        assert_eq!(parsed.fields.get("service").map(String::as_str), Some("auth"));
        assert!(parsed.timestamp_ms.is_some());
    }

    #[test]
    fn parses_logfmt_line() {
        let raw = br#"time=2026-12-02T12:00:00Z level=warn msg="slow query" duration_ms=420"#;
        let parsed = parse_line_bytes(raw, None);
        assert_eq!(parsed.format, LogFormatKind::Logfmt);
        assert_eq!(parsed.level, LogLevel::Warn);
        assert_eq!(parsed.message, "slow query");
        assert_eq!(parsed.fields.get("duration_ms").map(String::as_str), Some("420"));
    }

    #[test]
    fn parses_nginx_combined() {
        let raw = br#"10.0.0.1 - alice [02/Dec/2026:12:00:00 +0000] "GET /api/v1/health HTTP/1.1" 502 128 "-" "curl/8.0""#;
        let parsed = parse_line_bytes(raw, None);
        assert_eq!(parsed.format, LogFormatKind::Nginx);
        assert_eq!(parsed.level, LogLevel::Error);
        assert_eq!(parsed.fields.get("status").map(String::as_str), Some("502"));
    }

    #[test]
    fn parses_custom_toml_format() {
        let toml = r#"
[[format]]
name = "my_app"
pattern = '^(?P<ts>\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}) \[(?P<lvl>[A-Z]+)\] (?P<msg>.*)$'
timestamp_field = "ts"
level_field = "lvl"
message_field = "msg"
"#;
        let reg = CustomFormatRegistry::from_toml(toml).unwrap();
        let parsed = parse_line_str("2026-12-02 12:00:00 [ERROR] disk full", Some(&reg));
        assert_eq!(parsed.format, LogFormatKind::Custom("my_app".into()));
        assert_eq!(parsed.level, LogLevel::Error);
        assert_eq!(parsed.message, "disk full");
    }

    proptest! {
        #[test]
        fn parser_never_panics_on_arbitrary_bytes(data in prop::collection::vec(any::<u8>(), 0..512)) {
            let _ = parse_line_bytes(&data, None);
        }
    }
}
