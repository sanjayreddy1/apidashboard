use crate::index::SparseLineIndex;
use flate2::read::GzDecoder;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use tempfile::NamedTempFile;

/// Open a plain or compressed log file (`.gz`, `.zst`, `.zip`, `.tar`, `.tgz`, `.tar.gz`).
///
/// Compressed archives are streamed into a temporary file and memory-mapped so
/// memory usage stays bounded regardless of uncompressed size.
pub fn open_log_index(path: &Path) -> io::Result<SparseLineIndex> {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        let file = File::open(path)?;
        let gz = GzDecoder::new(file);
        return extract_tar_to_mmap(gz);
    }

    if name.ends_with(".tar") {
        let file = File::open(path)?;
        return extract_tar_to_mmap(file);
    }

    if name.ends_with(".gz") {
        let file = File::open(path)?;
        let mut gz = GzDecoder::new(file);
        let mut tmp = NamedTempFile::new()?;
        io::copy(&mut gz, &mut tmp)?;
        tmp.flush()?;
        return SparseLineIndex::open_mmap(tmp.path().to_path_buf(), Some(tmp));
    }

    if name.ends_with(".zst") || name.ends_with(".zstd") {
        let file = File::open(path)?;
        let mut dec = zstd::stream::Decoder::new(file)?;
        let mut tmp = NamedTempFile::new()?;
        io::copy(&mut dec, &mut tmp)?;
        tmp.flush()?;
        return SparseLineIndex::open_mmap(tmp.path().to_path_buf(), Some(tmp));
    }

    if name.ends_with(".zip") {
        let file = File::open(path)?;
        let mut archive = zip::ZipArchive::new(file)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let mut tmp = NamedTempFile::new()?;
        for i in 0..archive.len() {
            let mut entry = archive
                .by_index(i)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            if entry.is_dir() {
                continue;
            }
            io::copy(&mut entry, &mut tmp)?;
            tmp.write_all(b"\n")?;
        }
        tmp.flush()?;
        return SparseLineIndex::open_mmap(tmp.path().to_path_buf(), Some(tmp));
    }

    SparseLineIndex::open_mmap(path.to_path_buf(), None)
}

fn extract_tar_to_mmap<R: Read>(reader: R) -> io::Result<SparseLineIndex> {
    let mut archive = tar::Archive::new(reader);
    let mut tmp = NamedTempFile::new()?;
    for entry_res in archive.entries()? {
        let mut entry = entry_res?;
        if entry.header().entry_type().is_file() {
            io::copy(&mut entry, &mut tmp)?;
            tmp.write_all(b"\n")?;
        }
    }
    tmp.flush()?;
    SparseLineIndex::open_mmap(tmp.path().to_path_buf(), Some(tmp))
}
