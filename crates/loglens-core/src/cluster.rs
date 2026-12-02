use crate::index::SparseLineIndex;
use loglens_formats::custom::CustomFormatRegistry;
use loglens_formats::parse_line_bytes;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternCluster {
    pub id: usize,
    pub template: String,
    pub count: u64,
    pub sample_line: u64,
    pub first_seen_ms: Option<i64>,
    pub last_seen_ms: Option<i64>,
}

/// Drain-style log template clustering.
///
/// Normalizes variable tokens (numbers, hex/UUIDs, IPs) into `<>`, then groups
/// lines by `(token_count, first_token)` and token similarity >= `sim_threshold`.
pub fn cluster_patterns(
    index: &SparseLineIndex,
    custom: Option<&CustomFormatRegistry>,
    max_lines: usize,
    sim_threshold: f64,
) -> Vec<PatternCluster> {
    struct BucketCluster {
        id: usize,
        tokens: Vec<String>,
        count: u64,
        sample_line: u64,
        first_seen_ms: Option<i64>,
        last_seen_ms: Option<i64>,
    }

    let lines = index.read_lines(0, max_lines);
    let mut groups: HashMap<(usize, String), Vec<BucketCluster>> = HashMap::new();
    let mut next_id = 1usize;

    for (line_num, raw) in lines {
        if raw.iter().all(|b| b.is_ascii_whitespace()) {
            continue;
        }
        let parsed = parse_line_bytes(&raw, custom);
        let tokens: Vec<String> = parsed
            .message
            .split_whitespace()
            .map(mask_variable_token)
            .collect();
        if tokens.is_empty() {
            continue;
        }

        let key = (tokens.len(), tokens[0].clone());
        let bucket = groups.entry(key).or_default();

        let mut matched_idx: Option<usize> = None;
        let mut best_sim = 0.0f64;

        for (i, cl) in bucket.iter().enumerate() {
            let eq_count = cl
                .tokens
                .iter()
                .zip(tokens.iter())
                .filter(|(a, b)| a == b)
                .count();
            let sim = (eq_count as f64) / (tokens.len() as f64);
            if sim >= sim_threshold && sim > best_sim {
                best_sim = sim;
                matched_idx = Some(i);
            }
        }

        if let Some(idx) = matched_idx {
            let cl = &mut bucket[idx];
            for (t_cl, t_new) in cl.tokens.iter_mut().zip(tokens.iter()) {
                if t_cl != t_new {
                    *t_cl = "<>".to_string();
                }
            }
            cl.count += 1;
            if let Some(ts) = parsed.timestamp_ms {
                cl.first_seen_ms = Some(cl.first_seen_ms.map_or(ts, |f| f.min(ts)));
                cl.last_seen_ms = Some(cl.last_seen_ms.map_or(ts, |l| l.max(ts)));
            }
        } else {
            bucket.push(BucketCluster {
                id: next_id,
                tokens,
                count: 1,
                sample_line: line_num,
                first_seen_ms: parsed.timestamp_ms,
                last_seen_ms: parsed.timestamp_ms,
            });
            next_id += 1;
        }
    }

    let mut out: Vec<PatternCluster> = groups
        .into_values()
        .flatten()
        .map(|c| PatternCluster {
            id: c.id,
            template: c.tokens.join(" "),
            count: c.count,
            sample_line: c.sample_line,
            first_seen_ms: c.first_seen_ms,
            last_seen_ms: c.last_seen_ms,
        })
        .collect();

    out.sort_by(|a, b| b.count.cmp(&a.count));
    out
}

fn mask_variable_token(tok: &str) -> String {
    let trimmed = tok.trim_matches(|c: char| matches!(c, ',' | ';' | '(' | ')' | '[' | ']'));
    if trimmed.is_empty() {
        return tok.to_string();
    }
    // Pure integer or float
    if trimmed
        .bytes()
        .all(|b| b.is_ascii_digit() || b == b'.' || b == b'-')
        && trimmed.bytes().any(|b| b.is_ascii_digit())
    {
        return "<>".to_string();
    }
    // Hex / UUID / IPv4-like
    if trimmed.starts_with("0x")
        || (trimmed.contains('-') && trimmed.len() >= 16 && trimmed.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-'))
        || (trimmed.split('.').count() == 4
            && trimmed
                .split('.')
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())))
    {
        return "<>".to_string();
    }
    tok.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::sync::atomic::AtomicBool;
    use tempfile::NamedTempFile;

    #[test]
    fn clusters_similar_messages() {
        let mut tmp = NamedTempFile::new().unwrap();
        writeln!(tmp, "2026-12-02T12:00:00Z ERROR Connection to 10.0.0.1 failed after 42 ms").unwrap();
        writeln!(tmp, "2026-12-02T12:00:01Z ERROR Connection to 10.0.0.2 failed after 108 ms").unwrap();
        writeln!(tmp, "2026-12-02T12:00:02Z INFO User alice logged in").unwrap();
        tmp.flush().unwrap();

        let idx = SparseLineIndex::open_mmap(tmp.path().to_path_buf(), None).unwrap();
        idx.build_full_index(&AtomicBool::new(false), |_| {});

        let clusters = cluster_patterns(&idx, None, 100, 0.5);
        assert_eq!(clusters.len(), 2);
        assert_eq!(clusters[0].count, 2);
        assert_eq!(clusters[0].template, "ERROR Connection to <> failed after <> ms");
    }
}
