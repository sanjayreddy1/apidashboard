use crate::index::SparseLineIndex;
use loglens_formats::custom::CustomFormatRegistry;
use loglens_formats::{parse_line_bytes, ParsedLogLine};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergedLogLine {
    pub source_index: usize,
    pub line_number: u64,
    pub raw: String,
    pub parsed: ParsedLogLine,
}

#[derive(Eq, PartialEq)]
struct HeapItem {
    sort_ts: i64,
    source_index: usize,
    line_number: u64,
}

impl Ord for HeapItem {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.sort_ts
            .cmp(&other.sort_ts)
            .then_with(|| self.source_index.cmp(&other.source_index))
            .then_with(|| self.line_number.cmp(&other.line_number))
    }
}

impl PartialOrd for HeapItem {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// K-way merge multiple log files in chronological timestamp order.
pub fn merge_by_timestamp(
    sources: &[&SparseLineIndex],
    custom: Option<&CustomFormatRegistry>,
    limit: usize,
) -> Vec<MergedLogLine> {
    let mut heap: BinaryHeap<Reverse<HeapItem>> = BinaryHeap::new();
    let mut cursors: Vec<u64> = vec![0; sources.len()];
    let mut cache: Vec<Option<(String, ParsedLogLine)>> = vec![None; sources.len()];

    for (idx, src) in sources.iter().enumerate() {
        if let Some((ln, raw_bytes)) = src.read_lines(0, 1).into_iter().next() {
            let raw = String::from_utf8_lossy(&raw_bytes).into_owned();
            let parsed = parse_line_bytes(&raw_bytes, custom);
            let sort_ts = parsed.timestamp_ms.unwrap_or(i64::MAX);
            cache[idx] = Some((raw, parsed));
            cursors[idx] = ln + 1;
            heap.push(Reverse(HeapItem {
                sort_ts,
                source_index: idx,
                line_number: ln,
            }));
        }
    }

    let mut out = Vec::with_capacity(limit.min(1024));
    while out.len() < limit {
        let Some(Reverse(item)) = heap.pop() else {
            break;
        };
        if let Some((raw, parsed)) = cache[item.source_index].take() {
            out.push(MergedLogLine {
                source_index: item.source_index,
                line_number: item.line_number,
                raw,
                parsed,
            });
        }

        let next_ln = cursors[item.source_index];
        if let Some((ln, raw_bytes)) = sources[item.source_index]
            .read_lines(next_ln, 1)
            .into_iter()
            .next()
        {
            let raw = String::from_utf8_lossy(&raw_bytes).into_owned();
            let parsed = parse_line_bytes(&raw_bytes, custom);
            let sort_ts = parsed.timestamp_ms.unwrap_or(i64::MAX);
            cache[item.source_index] = Some((raw, parsed));
            cursors[item.source_index] = ln + 1;
            heap.push(Reverse(HeapItem {
                sort_ts,
                source_index: item.source_index,
                line_number: ln,
            }));
        }
    }

    out
}
