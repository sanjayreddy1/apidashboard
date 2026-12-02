# LogLens

**Open multi-GB logs locally in seconds — search fast, understand visually, never upload sensitive data.**

LogLens is a local-first log analyzer built with **Rust**, **Tauri v2**, and **React + TypeScript**.

## Features (v1.0)
- **Instant open & bounded memory**: Memory-mapped (`memmap2`) with a parallel sparse line index (`rayon` + `memchr`). First screen renders immediately while indexing completes in the background.
- **Auto-detected formats + custom TOML**: JSON lines, logfmt, syslog (RFC 3164/5424), nginx/Apache, Docker/Kubernetes CRI, and user-defined TOML regex formats.
- **Fast streaming search**: Plain (`aho-corasick`), regex (`regex::bytes`), and boolean/field queries (`level:error AND service:auth NOT healthcheck`) across all CPU cores, cancellable mid-flight.
- **Visual analysis**: Interactive event histogram, level coloring, structured JSON/logfmt columns, bookmarks, and jump-to-time.
- **Operations & incident workflows**: Follow mode (`notify` + incremental/rotation handling), compressed archives (`.gz`, `.zst`, `.zip`, `.tar`, `.tgz`), Drain-style pattern clustering, multi-file chronological merge, and CSV/JSONL export with PII redaction.
- **Same engine in CLI**: `loglens` binary for terminal and CI workflows.

## Quickstart

### CLI
```bash
# Inspect a log file or .gz/.zst/.zip archive
cargo run -p loglens-cli -- inspect path/to/app.log

# Search with boolean & field filters
cargo run -p loglens-cli -- search path/to/app.log "level:error AND service:auth"

# Cluster repeated log templates
cargo run -p loglens-cli -- cluster path/to/app.log

# Export redacted JSONL
cargo run -p loglens-cli -- export path/to/app.log --out clean.jsonl --redact
```

### Desktop App
```bash
npm --prefix ui install
cargo tauri dev
```

### Generate a 1 GB Benchmark File
```bash
cargo run --release -p loglens-benches --bin gen-big-log -- --out sample_1gb.log --size-mb 1024
cargo bench -p loglens-benches
```

## Architecture
```text
loglens/
├── Cargo.toml                  # Workspace
├── crates/
│   ├── loglens-formats/        # Parsers, timestamps, TOML custom formats
│   ├── loglens-core/           # Mmap sparse index, parallel search, Drain clustering, SQLite
│   └── loglens-cli/            # CLI built on loglens-core
├── src-tauri/                  # Tauri v2 shell, commands, streaming channels
├── ui/                         # React + TypeScript + Tailwind + TanStack Virtual + Zustand
├── benches/                    # Criterion benchmarks + 1 GB log generator
├── fuzz/                       # cargo-fuzz targets
└── docs/                       # Quickstart & custom format examples
```

## License
Apache-2.0
