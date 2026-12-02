use memchr::memchr;
use memmap2::Mmap;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::RwLock;
use tempfile::NamedTempFile;

pub const DEFAULT_CHECKPOINT_STRIDE: usize = 1024;
const CHUNK_SIZE: usize = 4 * 1024 * 1024; // 4 MiB chunks for parallel indexing

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexStats {
    pub file_size: u64,
    pub total_lines: u64,
    pub indexed_bytes: u64,
    pub complete: bool,
}

enum BackingStore {
    Empty,
    Mmap(Mmap),
}

impl BackingStore {
    fn as_slice(&self) -> &[u8] {
        match self {
            Self::Empty => &[],
            Self::Mmap(m) => m.as_ref(),
        }
    }
}

/// Memory-mapped file backing with a sparse line-offset index.
///
/// Checkpoints store the byte offset of every `stride`-th line (line 0, line `stride`, ...).
pub struct SparseLineIndex {
    path: PathBuf,
    _temp_guard: Option<NamedTempFile>,
    backing: RwLock<BackingStore>,
    stride: usize,
    checkpoints: RwLock<Vec<u64>>,
    total_lines: AtomicU64,
    indexed_bytes: AtomicU64,
    complete: AtomicBool,
}

impl SparseLineIndex {
    /// Open a plain file via memory mapping and immediately index the first screen prefix.
    pub fn open_mmap(path: PathBuf, temp_guard: Option<NamedTempFile>) -> io::Result<Self> {
        let file = File::open(&path)?;
        let len = file.metadata()?.len();
        let backing = if len == 0 {
            BackingStore::Empty
        } else {
            // SAFETY: The file is opened read-only; we handle truncation/rotation safely
            // by checking bounds on slice access.
            let mmap = unsafe { Mmap::map(&file)? };
            BackingStore::Mmap(mmap)
        };

        let index = Self {
            path,
            _temp_guard: temp_guard,
            backing: RwLock::new(backing),
            stride: DEFAULT_CHECKPOINT_STRIDE,
            checkpoints: RwLock::new(vec![0]),
            total_lines: AtomicU64::new(0),
            indexed_bytes: AtomicU64::new(0),
            complete: AtomicBool::new(len == 0),
        };

        if len > 0 {
            index.index_initial_prefix(2000);
        }
        Ok(index)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn stride(&self) -> usize {
        self.stride
    }

    pub fn file_size(&self) -> u64 {
        self.backing.read().unwrap().as_slice().len() as u64
    }

    pub fn stats(&self) -> IndexStats {
        IndexStats {
            file_size: self.file_size(),
            total_lines: self.total_lines.load(Ordering::Relaxed),
            indexed_bytes: self.indexed_bytes.load(Ordering::Relaxed),
            complete: self.complete.load(Ordering::Acquire),
        }
    }

    /// Synchronously index up to `max_lines` from the start so the first screen renders immediately.
    fn index_initial_prefix(&self, max_lines: usize) {
        let guard = self.backing.read().unwrap();
        let data = guard.as_slice();
        if data.is_empty() {
            self.complete.store(true, Ordering::Release);
            return;
        }

        let mut checkpoints = vec![0u64];
        let mut lines = 0u64;
        let mut pos = 0usize;

        while pos < data.len() && (lines as usize) < max_lines {
            if let Some(rel) = memchr(b'\n', &data[pos..]) {
                pos += rel + 1;
                lines += 1;
                if lines.is_multiple_of(self.stride as u64) && pos < data.len() {
                    checkpoints.push(pos as u64);
                }
            } else {
                // Final line without trailing newline
                lines += 1;
                pos = data.len();
                break;
            }
        }

        let finished = pos >= data.len();
        *self.checkpoints.write().unwrap() = checkpoints;
        self.total_lines.store(lines, Ordering::Relaxed);
        self.indexed_bytes.store(pos as u64, Ordering::Relaxed);
        self.complete.store(finished, Ordering::Release);
    }

    /// Build the full sparse line index in parallel using `rayon` and `memchr`.
    pub fn build_full_index<F>(&self, cancel: &AtomicBool, on_progress: F)
    where
        F: Fn(IndexStats) + Sync,
    {
        let guard = self.backing.read().unwrap();
        let data = guard.as_slice();
        if data.is_empty() {
            self.complete.store(true, Ordering::Release);
            return;
        }

        let len = data.len();
        let num_chunks = len.div_ceil(CHUNK_SIZE);
        let chunk_ranges: Vec<(usize, usize)> = (0..num_chunks)
            .map(|i| {
                let start = i * CHUNK_SIZE;
                let end = ((i + 1) * CHUNK_SIZE).min(len);
                (start, end)
            })
            .collect();

        // Count newlines in each chunk in parallel
        let chunk_counts: Vec<usize> = chunk_ranges
            .par_iter()
            .map(|&(start, end)| {
                if cancel.load(Ordering::Relaxed) {
                    return 0;
                }
                memchr::memchr_iter(b'\n', &data[start..end]).count()
            })
            .collect();

        if cancel.load(Ordering::Relaxed) {
            return;
        }

        // Compute prefix line counts per chunk so each chunk knows its starting line number
        let mut chunk_start_lines = Vec::with_capacity(num_chunks);
        let mut running = 0u64;
        for &c in &chunk_counts {
            chunk_start_lines.push(running);
            running += c as u64;
        }

        // Check if file does not end with '\n'
        let has_trailing_partial = !data.is_empty() && *data.last().unwrap() != b'\n';
        let total_lines = running + u64::from(has_trailing_partial);

        // Extract checkpoints per chunk in parallel
        let stride = self.stride as u64;
        let per_chunk_checkpoints: Vec<Vec<(u64, u64)>> = chunk_ranges
            .par_iter()
            .enumerate()
            .map(|(idx, &(start, end))| {
                if cancel.load(Ordering::Relaxed) {
                    return Vec::new();
                }
                let mut local = Vec::new();
                let base_line = chunk_start_lines[idx];
                let mut seen = 0u64;
                for rel in memchr::memchr_iter(b'\n', &data[start..end]) {
                    seen += 1;
                    let line_num = base_line + seen;
                    let byte_off = (start + rel + 1) as u64;
                    if line_num.is_multiple_of(stride) && (byte_off as usize) < len {
                        local.push((line_num, byte_off));
                    }
                }
                local
            })
            .collect();

        if cancel.load(Ordering::Relaxed) {
            return;
        }

        let mut checkpoints = Vec::with_capacity((total_lines / stride) as usize + 2);
        checkpoints.push(0);
        for vec in per_chunk_checkpoints {
            for (_, off) in vec {
                checkpoints.push(off);
            }
        }

        *self.checkpoints.write().unwrap() = checkpoints;
        self.total_lines.store(total_lines, Ordering::Relaxed);
        self.indexed_bytes.store(len as u64, Ordering::Relaxed);
        self.complete.store(true, Ordering::Release);
        on_progress(self.stats());
    }

    /// Read raw byte slices for `[start_line .. start_line + count)`.
    ///
    /// Returns `(line_number, raw_bytes_without_trailing_newline)` pairs.
    pub fn read_lines(&self, start_line: u64, count: usize) -> Vec<(u64, Vec<u8>)> {
        if count == 0 {
            return Vec::new();
        }

        let guard = self.backing.read().unwrap();
        let data = guard.as_slice();
        if data.is_empty() {
            return Vec::new();
        }

        let checkpoints = self.checkpoints.read().unwrap();
        let cp_idx = (start_line as usize) / self.stride;
        let (mut cur_line, mut pos) = if cp_idx < checkpoints.len() {
            ((cp_idx * self.stride) as u64, checkpoints[cp_idx] as usize)
        } else if let Some(&last_off) = checkpoints.last() {
            (
                ((checkpoints.len() - 1) * self.stride) as u64,
                last_off as usize,
            )
        } else {
            (0, 0)
        };
        drop(checkpoints);

        // Advance from checkpoint to start_line
        while cur_line < start_line && pos < data.len() {
            if let Some(rel) = memchr(b'\n', &data[pos..]) {
                pos += rel + 1;
                cur_line += 1;
            } else {
                pos = data.len();
                break;
            }
        }

        let mut out = Vec::with_capacity(count);
        while out.len() < count && pos < data.len() {
            let (end, next_pos) = if let Some(rel) = memchr(b'\n', &data[pos..]) {
                (pos + rel, pos + rel + 1)
            } else {
                (data.len(), data.len())
            };

            let mut slice = &data[pos..end];
            if slice.ends_with(b"\r") {
                slice = &slice[..slice.len() - 1];
            }
            out.push((cur_line, slice.to_vec()));
            cur_line += 1;
            pos = next_pos;
        }

        out
    }

    /// Return the byte offset of `line_num` if within the file.
    pub fn byte_offset_for_line(&self, line_num: u64) -> Option<u64> {
        let guard = self.backing.read().unwrap();
        let data = guard.as_slice();
        let checkpoints = self.checkpoints.read().unwrap();
        let cp_idx = (line_num as usize) / self.stride;
        let (mut cur_line, mut pos) = if cp_idx < checkpoints.len() {
            ((cp_idx * self.stride) as u64, checkpoints[cp_idx] as usize)
        } else {
            return None;
        };
        drop(checkpoints);

        while cur_line < line_num && pos < data.len() {
            if let Some(rel) = memchr(b'\n', &data[pos..]) {
                pos += rel + 1;
                cur_line += 1;
            } else {
                return None;
            }
        }
        if cur_line == line_num && pos <= data.len() {
            Some(pos as u64)
        } else {
            None
        }
    }

    /// Borrow the underlying memory-mapped bytes inside a closure.
    pub fn with_bytes<R>(&self, f: impl FnOnce(&[u8]) -> R) -> R {
        let guard = self.backing.read().unwrap();
        f(guard.as_slice())
    }

    /// Refresh the mmap if the file grew or was rotated/truncated on disk.
    ///
    /// Returns `Ok(true)` if new data or rotation was detected.
    pub fn refresh(&self) -> io::Result<bool> {
        let file = File::open(&self.path)?;
        let new_len = file.metadata()?.len();
        let prev_len = self.file_size();

        if new_len == prev_len {
            return Ok(false);
        }

        let new_backing = if new_len == 0 {
            BackingStore::Empty
        } else {
            let mmap = unsafe { Mmap::map(&file)? };
            BackingStore::Mmap(mmap)
        };

        *self.backing.write().unwrap() = new_backing;

        if new_len < prev_len {
            // File was truncated or rotated: rebuild from scratch
            self.index_initial_prefix(2000);
            if !self.complete.load(Ordering::Acquire) {
                let cancel = AtomicBool::new(false);
                self.build_full_index(&cancel, |_| {});
            }
            return Ok(true);
        }

        // Incremental index from previous indexed_bytes
        let guard = self.backing.read().unwrap();
        let data = guard.as_slice();
        let mut pos = self.indexed_bytes.load(Ordering::Relaxed) as usize;
        let mut lines = self.total_lines.load(Ordering::Relaxed);

        // If previous file didn't end with '\n', the last line was counted early; adjust.
        if pos > 0 && pos <= data.len() && data[pos - 1] != b'\n' && lines > 0 {
            lines -= 1;
            // Rewind pos to start of that partial line
            while pos > 0 && data[pos - 1] != b'\n' {
                pos -= 1;
            }
        }

        let mut checkpoints = self.checkpoints.write().unwrap();
        let stride = self.stride as u64;
        while pos < data.len() {
            if let Some(rel) = memchr(b'\n', &data[pos..]) {
                pos += rel + 1;
                lines += 1;
                if lines.is_multiple_of(stride) && pos < data.len() {
                    checkpoints.push(pos as u64);
                }
            } else {
                lines += 1;
                pos = data.len();
                break;
            }
        }

        self.total_lines.store(lines, Ordering::Relaxed);
        self.indexed_bytes.store(pos as u64, Ordering::Relaxed);
        self.complete.store(true, Ordering::Release);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn sparse_index_reads_crlf_and_partial_final_line() {
        let mut tmp = NamedTempFile::new().unwrap();
        tmp.write_all(b"line0\r\nline1\nline2_no_newline").unwrap();
        tmp.flush().unwrap();

        let idx = SparseLineIndex::open_mmap(tmp.path().to_path_buf(), None).unwrap();
        let cancel = AtomicBool::new(false);
        idx.build_full_index(&cancel, |_| {});

        assert_eq!(idx.stats().total_lines, 3);
        let lines = idx.read_lines(0, 5);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], (0, b"line0".to_vec()));
        assert_eq!(lines[1], (1, b"line1".to_vec()));
        assert_eq!(lines[2], (2, b"line2_no_newline".to_vec()));
    }

    proptest! {
        #[test]
        fn sparse_index_matches_naive_split(lines_vec in prop::collection::vec("[a-z0-9 ]{1,40}", 1..2500)) {
            let mut tmp = NamedTempFile::new().unwrap();
            let joined = lines_vec.join("\n");
            tmp.write_all(joined.as_bytes()).unwrap();
            tmp.flush().unwrap();

            let idx = SparseLineIndex::open_mmap(tmp.path().to_path_buf(), None).unwrap();
            let cancel = AtomicBool::new(false);
            idx.build_full_index(&cancel, |_| {});

            let stats = idx.stats();
            prop_assert_eq!(stats.total_lines as usize, lines_vec.len());

            let sample_start = lines_vec.len() / 2;
            let got = idx.read_lines(sample_start as u64, 5);
            for (offset, (ln, bytes)) in got.into_iter().enumerate() {
                prop_assert_eq!(ln as usize, sample_start + offset);
                let decoded = String::from_utf8_lossy(&bytes);
                prop_assert_eq!(decoded.as_ref(), lines_vec[sample_start + offset].as_str());
            }
        }
    }
}
