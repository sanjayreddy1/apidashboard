use crate::index::SparseLineIndex;
use aho_corasick::AhoCorasick;
use loglens_formats::custom::CustomFormatRegistry;
use loglens_formats::{parse_line_bytes, LogLevel, ParsedLogLine};
use memchr::{memchr, memchr_iter};
use rayon::prelude::*;
use regex::bytes::Regex as BytesRegex;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchMode {
    Plain,
    Regex,
    Query,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRequest {
    pub query: String,
    pub mode: SearchMode,
    #[serde(default)]
    pub case_sensitive: bool,
    #[serde(default)]
    pub levels: Vec<LogLevel>,
    #[serde(default)]
    pub start_time_ms: Option<i64>,
    #[serde(default)]
    pub end_time_ms: Option<i64>,
    #[serde(default = "default_max_hits")]
    pub max_hits: usize,
}

fn default_max_hits() -> usize {
    10_000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub line_number: u64,
    pub raw: String,
    pub parsed: ParsedLogLine,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchSummary {
    pub total_hits: usize,
    pub truncated: bool,
    pub cancelled: bool,
}

/// Boolean / field-aware query AST for `SearchMode::Query`.
#[derive(Debug, Clone)]
enum Expr {
    Term(String),
    Field { key: String, val: String },
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
}

impl Expr {
    fn parse(input: &str) -> Self {
        let tokens = tokenize_query(input);
        let (expr, _) = parse_or(&tokens, 0);
        expr.unwrap_or_else(|| Expr::Term(input.to_string()))
    }

    fn matches(&self, line_lower: &str, parsed: &ParsedLogLine, case_sensitive: bool, raw: &str) -> bool {
        match self {
            Expr::Term(t) => {
                if case_sensitive {
                    raw.contains(t.as_str())
                } else {
                    line_lower.contains(&t.to_ascii_lowercase())
                }
            }
            Expr::Field { key, val } => {
                let k_lower = key.to_ascii_lowercase();
                if k_lower == "level" || k_lower == "lvl" {
                    return parsed.level.as_str().eq_ignore_ascii_case(val);
                }
                if k_lower == "msg" || k_lower == "message" {
                    return if case_sensitive {
                        parsed.message.contains(val.as_str())
                    } else {
                        parsed
                            .message
                            .to_ascii_lowercase()
                            .contains(&val.to_ascii_lowercase())
                    };
                }
                parsed.fields.iter().any(|(fk, fv)| {
                    fk.eq_ignore_ascii_case(key)
                        && if case_sensitive {
                            fv.contains(val.as_str())
                        } else {
                            fv.to_ascii_lowercase().contains(&val.to_ascii_lowercase())
                        }
                })
            }
            Expr::Not(inner) => !inner.matches(line_lower, parsed, case_sensitive, raw),
            Expr::And(a, b) => {
                a.matches(line_lower, parsed, case_sensitive, raw)
                    && b.matches(line_lower, parsed, case_sensitive, raw)
            }
            Expr::Or(a, b) => {
                a.matches(line_lower, parsed, case_sensitive, raw)
                    || b.matches(line_lower, parsed, case_sensitive, raw)
            }
        }
    }
}

fn tokenize_query(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c == '(' || c == ')' {
            tokens.push(c.to_string());
            chars.next();
        } else if c == '"' {
            chars.next();
            let mut s = String::new();
            for ch in chars.by_ref() {
                if ch == '"' {
                    break;
                }
                s.push(ch);
            }
            tokens.push(s);
        } else {
            let mut s = String::new();
            while let Some(&ch) = chars.peek() {
                if ch.is_whitespace() || ch == '(' || ch == ')' {
                    break;
                }
                s.push(ch);
                chars.next();
            }
            tokens.push(s);
        }
    }
    tokens
}

fn parse_or(tokens: &[String], mut pos: usize) -> (Option<Expr>, usize) {
    let (mut left, next) = parse_and(tokens, pos);
    pos = next;
    while pos < tokens.len() && tokens[pos].eq_ignore_ascii_case("OR") {
        let (right, next2) = parse_and(tokens, pos + 1);
        pos = next2;
        if let (Some(l), Some(r)) = (left.take(), right) {
            left = Some(Expr::Or(Box::new(l), Box::new(r)));
        }
    }
    (left, pos)
}

fn parse_and(tokens: &[String], mut pos: usize) -> (Option<Expr>, usize) {
    let (mut left, next) = parse_not(tokens, pos);
    pos = next;
    while pos < tokens.len()
        && tokens[pos] != ")"
        && !tokens[pos].eq_ignore_ascii_case("OR")
    {
        if tokens[pos].eq_ignore_ascii_case("AND") {
            pos += 1;
        }
        let (right, next2) = parse_not(tokens, pos);
        pos = next2;
        if let (Some(l), Some(r)) = (left.take(), right) {
            left = Some(Expr::And(Box::new(l), Box::new(r)));
        } else {
            break;
        }
    }
    (left, pos)
}

fn parse_not(tokens: &[String], pos: usize) -> (Option<Expr>, usize) {
    if pos < tokens.len() && tokens[pos].eq_ignore_ascii_case("NOT") {
        let (inner, next) = parse_primary(tokens, pos + 1);
        return (inner.map(|e| Expr::Not(Box::new(e))), next);
    }
    parse_primary(tokens, pos)
}

fn parse_primary(tokens: &[String], pos: usize) -> (Option<Expr>, usize) {
    if pos >= tokens.len() {
        return (None, pos);
    }
    if tokens[pos] == "(" {
        let (inner, mut next) = parse_or(tokens, pos + 1);
        if next < tokens.len() && tokens[next] == ")" {
            next += 1;
        }
        return (inner, next);
    }
    if tokens[pos] == ")" {
        return (None, pos);
    }
    let tok = &tokens[pos];
    if let Some((k, v)) = tok.split_once(':') {
        if !k.is_empty() && !v.is_empty() {
            return (
                Some(Expr::Field {
                    key: k.to_string(),
                    val: v.to_string(),
                }),
                pos + 1,
            );
        }
    }
    (Some(Expr::Term(tok.clone())), pos + 1)
}

/// Execute a parallel, cancellable search across the memory-mapped file.
///
/// Streams hit batches to `on_batch` as chunks finish.
pub fn search_index<F>(
    index: &SparseLineIndex,
    req: &SearchRequest,
    custom: Option<&CustomFormatRegistry>,
    cancel: &AtomicBool,
    mut on_batch: F,
) -> Result<SearchSummary, regex::Error>
where
    F: FnMut(&[SearchHit]),
{
    let ac = match req.mode {
        SearchMode::Plain if !req.query.is_empty() => Some(
            AhoCorasick::builder()
                .ascii_case_insensitive(!req.case_sensitive)
                .build([&req.query])
                .expect("valid aho-corasick pattern"),
        ),
        _ => None,
    };

    let regex = match req.mode {
        SearchMode::Regex if !req.query.is_empty() => {
            let pat = if req.case_sensitive {
                req.query.clone()
            } else {
                format!("(?i){}", req.query)
            };
            Some(BytesRegex::new(&pat)?)
        }
        _ => None,
    };

    let expr = match req.mode {
        SearchMode::Query if !req.query.trim().is_empty() => Some(Expr::parse(&req.query)),
        _ => None,
    };

    let mut total_hits = 0usize;
    let mut truncated = false;

    index.with_bytes(|data| {
        if data.is_empty() {
            return;
        }

        // Partition into ~4 MiB line-aligned chunks
        let chunk_target = 4 * 1024 * 1024;
        let mut boundaries = vec![0usize];
        let mut cursor = chunk_target;
        while cursor < data.len() {
            if let Some(rel) = memchr(b'\n', &data[cursor..]) {
                let b = cursor + rel + 1;
                boundaries.push(b);
                cursor = b + chunk_target;
            } else {
                break;
            }
        }
        boundaries.push(data.len());

        // Compute starting line number for each chunk
        let chunk_line_counts: Vec<u64> = boundaries
            .windows(2)
            .collect::<Vec<_>>()
            .par_iter()
            .map(|w| memchr_iter(b'\n', &data[w[0]..w[1]]).count() as u64)
            .collect();

        let mut chunk_start_lines = Vec::with_capacity(chunk_line_counts.len());
        let mut acc = 0u64;
        for c in chunk_line_counts {
            chunk_start_lines.push(acc);
            acc += c;
        }

        // Process chunks in parallel and collect hits in chunk order
        let chunk_results: Vec<Vec<SearchHit>> = (0..boundaries.len() - 1)
            .into_par_iter()
            .map(|chunk_idx| {
                if cancel.load(Ordering::Relaxed) {
                    return Vec::new();
                }
                let start = boundaries[chunk_idx];
                let end = boundaries[chunk_idx + 1];
                let mut line_num = chunk_start_lines[chunk_idx];
                let mut pos = start;
                let mut hits = Vec::new();

                while pos < end {
                    if cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    let (line_end, next_pos) = if let Some(rel) = memchr(b'\n', &data[pos..end]) {
                        (pos + rel, pos + rel + 1)
                    } else {
                        (end, end)
                    };

                    let mut line_bytes = &data[pos..line_end];
                    if line_bytes.ends_with(b"\r") {
                        line_bytes = &line_bytes[..line_bytes.len() - 1];
                    }

                    let fast_match = match (&ac, &regex) {
                        (Some(a), _) => a.is_match(line_bytes),
                        (_, Some(r)) => r.is_match(line_bytes),
                        _ => true,
                    };

                    if fast_match {
                        let parsed = parse_line_bytes(line_bytes, custom);
                        let level_ok = req.levels.is_empty() || req.levels.contains(&parsed.level);
                        let time_ok = match (req.start_time_ms, req.end_time_ms) {
                            (Some(s), Some(e)) => {
                                parsed.timestamp_ms.map(|t| t >= s && t <= e).unwrap_or(false)
                            }
                            (Some(s), None) => parsed.timestamp_ms.map(|t| t >= s).unwrap_or(false),
                            (None, Some(e)) => parsed.timestamp_ms.map(|t| t <= e).unwrap_or(false),
                            (None, None) => true,
                        };

                        if level_ok && time_ok {
                            let raw = String::from_utf8_lossy(line_bytes).into_owned();
                            let expr_ok = match &expr {
                                Some(ex) => {
                                    let lower = if req.case_sensitive {
                                        String::new()
                                    } else {
                                        raw.to_ascii_lowercase()
                                    };
                                    ex.matches(&lower, &parsed, req.case_sensitive, &raw)
                                }
                                None => true,
                            };

                            if expr_ok {
                                hits.push(SearchHit {
                                    line_number: line_num,
                                    raw,
                                    parsed,
                                });
                            }
                        }
                    }

                    line_num += 1;
                    pos = next_pos;
                }

                hits
            })
            .collect();

        for mut batch in chunk_results {
            if batch.is_empty() {
                continue;
            }
            if total_hits + batch.len() > req.max_hits {
                let remaining = req.max_hits.saturating_sub(total_hits);
                batch.truncate(remaining);
                if !batch.is_empty() {
                    on_batch(&batch);
                    total_hits += batch.len();
                }
                truncated = true;
                break;
            }
            on_batch(&batch);
            total_hits += batch.len();
        }
    });

    Ok(SearchSummary {
        total_hits,
        truncated,
        cancelled: cancel.load(Ordering::Relaxed),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn boolean_and_field_search() {
        let mut tmp = NamedTempFile::new().unwrap();
        writeln!(tmp, r#"{{"level":"error","service":"auth","msg":"token expired"}}"#).unwrap();
        writeln!(tmp, r#"{{"level":"info","service":"auth","msg":"login ok"}}"#).unwrap();
        writeln!(tmp, r#"{{"level":"error","service":"billing","msg":"card declined"}}"#).unwrap();
        tmp.flush().unwrap();

        let idx = SparseLineIndex::open_mmap(tmp.path().to_path_buf(), None).unwrap();
        let cancel = AtomicBool::new(false);
        idx.build_full_index(&cancel, |_| {});

        let req = SearchRequest {
            query: "level:error AND service:auth NOT declined".into(),
            mode: SearchMode::Query,
            case_sensitive: false,
            levels: vec![],
            start_time_ms: None,
            end_time_ms: None,
            max_hits: 100,
        };
        let mut hits = Vec::new();
        let summary = search_index(&idx, &req, None, &cancel, |b| hits.extend_from_slice(b)).unwrap();
        assert_eq!(summary.total_hits, 1);
        assert_eq!(hits[0].line_number, 0);
    }
}
