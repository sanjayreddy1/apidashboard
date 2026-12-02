use crate::index::SparseLineIndex;
use loglens_formats::custom::CustomFormatRegistry;
use loglens_formats::{parse_line_bytes, LogLevel};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistogramBucket {
    pub start_ms: i64,
    pub end_ms: i64,
    pub total: u64,
    pub warn: u64,
    pub error: u64,
}

/// Compute an event histogram across up to `max_sample_lines` (or full file when small).
pub fn compute_histogram(
    index: &SparseLineIndex,
    custom: Option<&CustomFormatRegistry>,
    buckets: usize,
    max_lines: usize,
) -> Vec<HistogramBucket> {
    let buckets = buckets.clamp(4, 240);
    let lines = index.read_lines(0, max_lines);
    let mut events: Vec<(i64, LogLevel)> = Vec::new();
    let mut min_ts = i64::MAX;
    let mut max_ts = i64::MIN;

    for (_, raw) in lines {
        let parsed = parse_line_bytes(&raw, custom);
        if let Some(ts) = parsed.timestamp_ms {
            min_ts = min_ts.min(ts);
            max_ts = max_ts.max(ts);
            events.push((ts, parsed.level));
        }
    }

    if events.is_empty() || min_ts == i64::MAX {
        return Vec::new();
    }

    let span = (max_ts - min_ts).max(1);
    let step = (span as f64 / buckets as f64).ceil().max(1.0) as i64;
    let mut out: Vec<HistogramBucket> = (0..buckets)
        .map(|i| {
            let start_ms = min_ts + (i as i64) * step;
            HistogramBucket {
                start_ms,
                end_ms: start_ms + step,
                total: 0,
                warn: 0,
                error: 0,
            }
        })
        .collect();

    for (ts, lvl) in events {
        let idx = (((ts - min_ts) / step) as usize).min(buckets - 1);
        out[idx].total += 1;
        match lvl {
            LogLevel::Warn => out[idx].warn += 1,
            LogLevel::Error | LogLevel::Fatal => out[idx].error += 1,
            _ => {}
        }
    }

    out
}

/// Find the first line number whose parsed timestamp is `>= target_ms`.
pub fn jump_to_time(
    index: &SparseLineIndex,
    custom: Option<&CustomFormatRegistry>,
    target_ms: i64,
) -> Option<u64> {
    let total = index.stats().total_lines;
    if total == 0 {
        return None;
    }

    // Binary search using sparse checkpoints first, then linear scan within one stride
    let stride = index.stride() as u64;
    let mut low_cp = 0u64;
    let mut high_cp = total / stride;

    while low_cp < high_cp {
        let mid_cp = low_cp + (high_cp - low_cp) / 2;
        let line_num = mid_cp * stride;
        let ts_opt = index
            .read_lines(line_num, 1)
            .into_iter()
            .next()
            .and_then(|(_, raw)| parse_line_bytes(&raw, custom).timestamp_ms);

        match ts_opt {
            Some(ts) if ts < target_ms => low_cp = mid_cp + 1,
            _ => high_cp = mid_cp,
        }
    }

    let scan_start = low_cp.saturating_sub(1) * stride;
    let window = index.read_lines(scan_start, (stride as usize) * 2);
    for (ln, raw) in window {
        if let Some(ts) = parse_line_bytes(&raw, custom).timestamp_ms {
            if ts >= target_ms {
                return Some(ln);
            }
        }
    }
    None
}
