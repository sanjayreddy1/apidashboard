use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use loglens_core::cluster::cluster_patterns;
use loglens_core::export::{write_export, ExportFormat, ExportRow, RedactConfig};
use loglens_core::follow::FollowHandle;
use loglens_core::histogram::compute_histogram;
use loglens_core::merge::merge_by_timestamp;
use loglens_core::search::{search_index, SearchMode, SearchRequest};
use loglens_core::LogEngine;
use loglens_formats::custom::CustomFormatRegistry;
use loglens_formats::timestamp::parse_timestamp_ms;
use loglens_formats::LogLevel;
use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "loglens", version, about = "High-performance local log analyzer")]
struct Cli {
    /// Optional TOML file defining custom log formats
    #[arg(long, global = true)]
    formats: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, Copy, ValueEnum)]
enum CliSearchMode {
    Plain,
    Regex,
    Query,
}

impl From<CliSearchMode> for SearchMode {
    fn from(m: CliSearchMode) -> Self {
        match m {
            CliSearchMode::Plain => SearchMode::Plain,
            CliSearchMode::Regex => SearchMode::Regex,
            CliSearchMode::Query => SearchMode::Query,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum CliExportFormat {
    Csv,
    Jsonl,
}

#[derive(Subcommand)]
enum Commands {
    /// Inspect file format, line count, and histogram summary
    Inspect {
        file: PathBuf,
        #[arg(long, default_value_t = 20)]
        buckets: usize,
    },
    /// Search a log file (plain, regex, or boolean/field query)
    Search {
        file: PathBuf,
        query: String,
        #[arg(long, value_enum, default_value_t = CliSearchMode::Query)]
        mode: CliSearchMode,
        #[arg(long)]
        case_sensitive: bool,
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        to: Option<String>,
        #[arg(long, default_value_t = 1000)]
        max_hits: usize,
        #[arg(long)]
        json: bool,
    },
    /// Cluster log lines into Drain-style templates
    Cluster {
        file: PathBuf,
        #[arg(long, default_value_t = 50000)]
        max_lines: usize,
        #[arg(long, default_value_t = 0.5)]
        threshold: f64,
    },
    /// Export matching lines to CSV or JSONL with optional PII redaction
    Export {
        file: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, value_enum, default_value_t = CliExportFormat::Jsonl)]
        format: CliExportFormat,
        #[arg(long, default_value = "")]
        query: String,
        #[arg(long)]
        redact: bool,
        #[arg(long, default_value_t = 100000)]
        max_hits: usize,
    },
    /// Merge multiple log files chronologically by timestamp
    Merge {
        files: Vec<PathBuf>,
        #[arg(long, default_value_t = 500)]
        limit: usize,
    },
    /// Follow a growing or rotating log file
    Tail {
        file: PathBuf,
        #[arg(long, default_value_t = 20)]
        lines: usize,
    },
}

fn load_custom(path: Option<&PathBuf>) -> Result<Option<Arc<CustomFormatRegistry>>> {
    let Some(p) = path else {
        return Ok(None);
    };
    let text = std::fs::read_to_string(p)
        .with_context(|| format!("reading custom formats from {}", p.display()))?;
    let reg = CustomFormatRegistry::from_toml(&text)?;
    Ok(Some(Arc::new(reg)))
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let custom = load_custom(cli.formats.as_ref())?;
    let cancel = AtomicBool::new(false);

    match cli.command {
        Commands::Inspect { file, buckets } => {
            let engine = LogEngine::open(&file, custom)?;
            engine.build_full_index(&cancel, |_| {});
            let info = engine.info();
            println!("File: {}", info.path);
            println!("Format: {:?}", info.detected_format);
            println!("Size: {} bytes", info.stats.file_size);
            println!("Lines: {}", info.stats.total_lines);

            let hist = compute_histogram(&engine.index, engine.custom_formats.as_deref(), buckets, 100_000);
            if !hist.is_empty() {
                println!("\nEvent Histogram ({} buckets):", hist.len());
                for b in hist {
                    println!(
                        "  [{} .. {}] total={} warn={} err={}",
                        b.start_ms, b.end_ms, b.total, b.warn, b.error
                    );
                }
            }
        }
        Commands::Search {
            file,
            query,
            mode,
            case_sensitive,
            from,
            to,
            max_hits,
            json,
        } => {
            let engine = LogEngine::open(&file, custom)?;
            engine.build_full_index(&cancel, |_| {});
            let req = SearchRequest {
                query,
                mode: mode.into(),
                case_sensitive,
                levels: Vec::<LogLevel>::new(),
                start_time_ms: from.as_deref().and_then(parse_timestamp_ms),
                end_time_ms: to.as_deref().and_then(parse_timestamp_ms),
                max_hits,
            };
            let summary = search_index(&engine.index, &req, engine.custom_formats.as_deref(), &cancel, |batch| {
                for hit in batch {
                    if json {
                        println!("{}", serde_json::to_string(hit).unwrap_or_default());
                    } else {
                        println!("{}: {}", hit.line_number + 1, hit.raw);
                    }
                }
            })?;
            eprintln!(
                "Hits: {} (truncated={})",
                summary.total_hits, summary.truncated
            );
        }
        Commands::Cluster {
            file,
            max_lines,
            threshold,
        } => {
            let engine = LogEngine::open(&file, custom)?;
            engine.build_full_index(&cancel, |_| {});
            let clusters = cluster_patterns(
                &engine.index,
                engine.custom_formats.as_deref(),
                max_lines,
                threshold,
            );
            for c in clusters {
                println!("[{:>6}x] (line {}) {}", c.count, c.sample_line + 1, c.template);
            }
        }
        Commands::Export {
            file,
            out,
            format,
            query,
            redact,
            max_hits,
        } => {
            let engine = LogEngine::open(&file, custom)?;
            engine.build_full_index(&cancel, |_| {});
            let req = SearchRequest {
                query,
                mode: SearchMode::Query,
                case_sensitive: false,
                levels: vec![],
                start_time_ms: None,
                end_time_ms: None,
                max_hits,
            };
            let mut rows = Vec::new();
            search_index(&engine.index, &req, engine.custom_formats.as_deref(), &cancel, |batch| {
                for hit in batch {
                    rows.push(ExportRow {
                        line_number: hit.line_number,
                        raw: hit.raw.clone(),
                        parsed: hit.parsed.clone(),
                    });
                }
            })?;
            let out_file = File::create(&out)?;
            let fmt = match format {
                CliExportFormat::Csv => ExportFormat::Csv,
                CliExportFormat::Jsonl => ExportFormat::Jsonl,
            };
            let redact_cfg = if redact {
                RedactConfig::all()
            } else {
                RedactConfig::default()
            };
            write_export(out_file, &rows, fmt, &redact_cfg)?;
            println!("Exported {} rows to {}", rows.len(), out.display());
        }
        Commands::Merge { files, limit } => {
            let mut engines = Vec::with_capacity(files.len());
            for f in &files {
                let eng = LogEngine::open(f, custom.clone())?;
                eng.build_full_index(&cancel, |_| {});
                engines.push(eng);
            }
            let refs: Vec<_> = engines.iter().map(|e| e.index.as_ref()).collect();
            let merged = merge_by_timestamp(&refs, custom.as_deref(), limit);
            for item in merged {
                println!("[src:{} #{}] {}", item.source_index, item.line_number + 1, item.raw);
            }
        }
        Commands::Tail { file, lines } => {
            let engine = LogEngine::open(&file, custom)?;
            engine.build_full_index(&cancel, |_| {});
            let mut printed = engine.index.stats().total_lines;
            let start = printed.saturating_sub(lines as u64);
            for lv in engine.get_lines(start, lines) {
                println!("{}: {}", lv.line_number + 1, lv.raw);
            }

            let (tx, rx) = std::sync::mpsc::channel();
            let _follow = FollowHandle::start(engine.index.clone(), move |stats| {
                let _ = tx.send(stats);
            })?;

            while let Ok(stats) = rx.recv_timeout(Duration::from_secs(3600)) {
                if stats.total_lines < printed {
                    eprintln!("--- file rotated/truncated ---");
                    printed = 0;
                }
                if stats.total_lines > printed {
                    let count = (stats.total_lines - printed) as usize;
                    for lv in engine.get_lines(printed, count) {
                        println!("{}: {}", lv.line_number + 1, lv.raw);
                    }
                    printed = stats.total_lines;
                }
            }
        }
    }

    Ok(())
}
