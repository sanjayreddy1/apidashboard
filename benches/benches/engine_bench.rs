use criterion::{criterion_group, criterion_main, Criterion};
use loglens_core::index::SparseLineIndex;
use loglens_core::search::{search_index, SearchMode, SearchRequest};
use std::io::Write;
use std::sync::atomic::AtomicBool;
use tempfile::NamedTempFile;

fn make_sample_file(lines: usize) -> NamedTempFile {
    let mut tmp = NamedTempFile::new().unwrap();
    for i in 0..lines {
        writeln!(
            tmp,
            r#"{{"ts":"2026-12-02T12:00:00Z","level":"{}","service":"api","req":{},"msg":"processed request"}}"#,
            if i % 20 == 0 { "error" } else { "info" },
            i
        )
        .unwrap();
    }
    tmp.flush().unwrap();
    tmp
}

fn bench_index_and_search(c: &mut Criterion) {
    let sample = make_sample_file(50_000);
    let cancel = AtomicBool::new(false);

    c.bench_function("sparse_index_50k_lines", |b| {
        b.iter(|| {
            let idx = SparseLineIndex::open_mmap(sample.path().to_path_buf(), None).unwrap();
            idx.build_full_index(&cancel, |_| {});
        })
    });

    let idx = SparseLineIndex::open_mmap(sample.path().to_path_buf(), None).unwrap();
    idx.build_full_index(&cancel, |_| {});
    let req = SearchRequest {
        query: "error".into(),
        mode: SearchMode::Plain,
        case_sensitive: false,
        levels: vec![],
        start_time_ms: None,
        end_time_ms: None,
        max_hits: 5000,
    };

    c.bench_function("parallel_search_50k_lines", |b| {
        b.iter(|| {
            let _ = search_index(&idx, &req, None, &cancel, |_| {});
        })
    });
}

criterion_group!(benches, bench_index_and_search);
criterion_main!(benches);
