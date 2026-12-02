pub mod cluster;
pub mod export;
pub mod follow;
pub mod histogram;
pub mod index;
pub mod merge;
pub mod search;
pub mod source;
pub mod storage;

use index::{IndexStats, SparseLineIndex};
use loglens_formats::custom::CustomFormatRegistry;
use loglens_formats::{detect_format, parse_line_bytes, LogFormatKind, ParsedLogLine};
use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineView {
    pub line_number: u64,
    pub raw: String,
    pub parsed: ParsedLogLine,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenFileInfo {
    pub path: String,
    pub detected_format: LogFormatKind,
    pub stats: IndexStats,
}

/// High-level engine facade wrapping a `SparseLineIndex` and format registry.
pub struct LogEngine {
    pub index: Arc<SparseLineIndex>,
    pub custom_formats: Option<Arc<CustomFormatRegistry>>,
    pub detected_format: LogFormatKind,
}

impl LogEngine {
    pub fn open(path: &Path, custom_formats: Option<Arc<CustomFormatRegistry>>) -> io::Result<Self> {
        let index = Arc::new(source::open_log_index(path)?);
        let sample_raw = index.read_lines(0, 64);
        let refs: Vec<&[u8]> = sample_raw.iter().map(|(_, b)| b.as_slice()).collect();
        let detected_format = detect_format(&refs, custom_formats.as_deref());

        Ok(Self {
            index,
            custom_formats,
            detected_format,
        })
    }

    pub fn info(&self) -> OpenFileInfo {
        OpenFileInfo {
            path: self.index.path().display().to_string(),
            detected_format: self.detected_format.clone(),
            stats: self.index.stats(),
        }
    }

    pub fn build_full_index<F>(&self, cancel: &AtomicBool, on_progress: F)
    where
        F: Fn(IndexStats) + Sync,
    {
        self.index.build_full_index(cancel, on_progress);
    }

    pub fn get_lines(&self, start_line: u64, count: usize) -> Vec<LineView> {
        self.index
            .read_lines(start_line, count)
            .into_iter()
            .map(|(line_number, bytes)| {
                let parsed = parse_line_bytes(&bytes, self.custom_formats.as_deref());
                let raw = String::from_utf8_lossy(&bytes).into_owned();
                LineView {
                    line_number,
                    raw,
                    parsed,
                }
            })
            .collect()
    }
}
