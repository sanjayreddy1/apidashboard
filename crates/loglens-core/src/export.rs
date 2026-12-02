use loglens_formats::ParsedLogLine;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::io::{self, Write};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Csv,
    Jsonl,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RedactConfig {
    pub mask_ips: bool,
    pub mask_emails: bool,
    pub mask_tokens: bool,
}

impl RedactConfig {
    pub fn all() -> Self {
        Self {
            mask_ips: true,
            mask_emails: true,
            mask_tokens: true,
        }
    }

    pub fn redact_text(&self, input: &str) -> String {
        static IPV4_RE: OnceLock<Regex> = OnceLock::new();
        static EMAIL_RE: OnceLock<Regex> = OnceLock::new();
        static TOKEN_RE: OnceLock<Regex> = OnceLock::new();

        let mut out = input.to_string();
        if self.mask_ips {
            let re = IPV4_RE.get_or_init(|| {
                Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").unwrap()
            });
            out = re.replace_all(&out, "[REDACTED_IP]").into_owned();
        }
        if self.mask_emails {
            let re = EMAIL_RE.get_or_init(|| {
                Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}").unwrap()
            });
            out = re.replace_all(&out, "[REDACTED_EMAIL]").into_owned();
        }
        if self.mask_tokens {
            let re = TOKEN_RE.get_or_init(|| {
                Regex::new(r"(?i)(?:bearer\s+[A-Za-z0-9._-]+|sk-[A-Za-z0-9]{16,}|ghp_[A-Za-z0-9]{20,}|eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+)").unwrap()
            });
            out = re.replace_all(&out, "[REDACTED_TOKEN]").into_owned();
        }
        out
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportRow {
    pub line_number: u64,
    pub raw: String,
    pub parsed: ParsedLogLine,
}

pub fn write_export<W: Write>(
    writer: W,
    rows: &[ExportRow],
    format: ExportFormat,
    redact: &RedactConfig,
) -> io::Result<()> {
    match format {
        ExportFormat::Csv => {
            let mut wtr = csv::Writer::from_writer(writer);
            wtr.write_record(["line_number", "timestamp_ms", "level", "message", "fields_json"])?;
            for row in rows {
                let ts = row
                    .parsed
                    .timestamp_ms
                    .map(|t| t.to_string())
                    .unwrap_or_default();
                let msg = redact.redact_text(&row.parsed.message);
                let fields_json = redact.redact_text(
                    &serde_json::to_string(&row.parsed.fields).unwrap_or_else(|_| "{}".into()),
                );
                wtr.write_record([
                    row.line_number.to_string(),
                    ts,
                    row.parsed.level.as_str().to_string(),
                    msg,
                    fields_json,
                ])?;
            }
            wtr.flush()?;
            Ok(())
        }
        ExportFormat::Jsonl => {
            let mut w = writer;
            for row in rows {
                let mut cloned = row.parsed.clone();
                cloned.message = redact.redact_text(&cloned.message);
                for v in cloned.fields.values_mut() {
                    *v = redact.redact_text(v);
                }
                let val = serde_json::json!({
                    "line_number": row.line_number,
                    "timestamp_ms": cloned.timestamp_ms,
                    "level": cloned.level,
                    "message": cloned.message,
                    "fields": cloned.fields,
                });
                serde_json::to_writer(&mut w, &val)?;
                w.write_all(b"\n")?;
            }
            w.flush()?;
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_pii_and_tokens() {
        let cfg = RedactConfig::all();
        let text = "user alice@example.com from 192.168.1.42 used Bearer abc.def.ghi";
        let redacted = cfg.redact_text(text);
        assert!(!redacted.contains("alice@example.com"));
        assert!(!redacted.contains("192.168.1.42"));
        assert!(!redacted.contains("abc.def.ghi"));
    }
}
