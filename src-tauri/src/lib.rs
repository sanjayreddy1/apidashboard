use loglens_core::cluster::{cluster_patterns, PatternCluster};
use loglens_core::export::{write_export, ExportFormat, ExportRow, RedactConfig};
use loglens_core::follow::FollowHandle;
use loglens_core::histogram::{compute_histogram, jump_to_time as core_jump_to_time, HistogramBucket};
use loglens_core::index::IndexStats;
use loglens_core::search::{search_index, SearchHit, SearchMode, SearchRequest, SearchSummary};
use loglens_core::storage::{Bookmark, LocalStore};
use loglens_core::{LineView, LogEngine, OpenFileInfo};
use loglens_formats::timestamp::parse_timestamp_ms;
use serde::Serialize;
use std::collections::HashMap;
use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tauri::ipc::Channel;
use tauri::{Manager, State};

pub struct AppState {
    engines: Mutex<HashMap<String, Arc<LogEngine>>>,
    search_cancels: Mutex<HashMap<String, Arc<AtomicBool>>>,
    follow_handles: Mutex<HashMap<String, FollowHandle>>,
    store: Mutex<LocalStore>,
    next_id: AtomicU64,
}

impl AppState {
    fn new(db_path: PathBuf) -> Result<Self, String> {
        let store = LocalStore::open(&db_path).map_err(|e| e.to_string())?;
        Ok(Self {
            engines: Mutex::new(HashMap::new()),
            search_cancels: Mutex::new(HashMap::new()),
            follow_handles: Mutex::new(HashMap::new()),
            store: Mutex::new(store),
            next_id: AtomicU64::new(1),
        })
    }

    fn alloc_id(&self, prefix: &str) -> String {
        let n = self.next_id.fetch_add(1, Ordering::Relaxed);
        format!("{prefix}-{n}")
    }

    fn get_engine(&self, tab_id: &str) -> Result<Arc<LogEngine>, String> {
        self.engines
            .lock()
            .unwrap()
            .get(tab_id)
            .cloned()
            .ok_or_else(|| format!("unknown tab_id: {tab_id}"))
    }
}

#[derive(Clone, Serialize)]
pub struct TabOpenResult {
    pub tab_id: String,
    pub info: OpenFileInfo,
}

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SearchStreamEvent {
    Hits { hits: Vec<SearchHit> },
    Done { summary: SearchSummary },
}

#[tauri::command]
fn open_file(
    path: String,
    on_progress: Channel<IndexStats>,
    state: State<'_, AppState>,
) -> Result<TabOpenResult, String> {
    let engine = Arc::new(LogEngine::open(PathBuf::from(&path).as_path(), None).map_err(|e| e.to_string())?);
    let info = engine.info();
    let tab_id = state.alloc_id("tab");
    state.engines.lock().unwrap().insert(tab_id.clone(), engine.clone());

    if let Ok(store) = state.store.lock() {
        let _ = store.record_session_file(&path);
    }

    std::thread::spawn(move || {
        let cancel = AtomicBool::new(false);
        engine.build_full_index(&cancel, |stats| {
            let _ = on_progress.send(stats);
        });
    });

    Ok(TabOpenResult { tab_id, info })
}

#[tauri::command]
fn close_file(tab_id: String, state: State<'_, AppState>) -> Result<(), String> {
    if let Some(fh) = state.follow_handles.lock().unwrap().remove(&tab_id) {
        fh.stop();
    }
    state.engines.lock().unwrap().remove(&tab_id);
    Ok(())
}

#[tauri::command]
fn get_lines(
    tab_id: String,
    start_line: u64,
    count: usize,
    state: State<'_, AppState>,
) -> Result<Vec<LineView>, String> {
    let engine = state.get_engine(&tab_id)?;
    Ok(engine.get_lines(start_line, count.min(500)))
}

#[tauri::command]
fn start_search(
    tab_id: String,
    request: SearchRequest,
    on_event: Channel<SearchStreamEvent>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let engine = state.get_engine(&tab_id)?;
    let search_id = state.alloc_id("search");
    let cancel = Arc::new(AtomicBool::new(false));
    state
        .search_cancels
        .lock()
        .unwrap()
        .insert(search_id.clone(), cancel.clone());

    if !request.query.trim().is_empty() {
        if let Ok(store) = state.store.lock() {
            let _ = store.record_search(&request.query, "query");
        }
    }

    std::thread::spawn(move || {
        let res = search_index(
            &engine.index,
            &request,
            engine.custom_formats.as_deref(),
            &cancel,
            |batch| {
                if !batch.is_empty() {
                    let _ = on_event.send(SearchStreamEvent::Hits {
                        hits: batch.to_vec(),
                    });
                }
            },
        );
        let summary = res.unwrap_or(SearchSummary {
            total_hits: 0,
            truncated: false,
            cancelled: true,
        });
        let _ = on_event.send(SearchStreamEvent::Done { summary });
    });

    Ok(search_id)
}

#[tauri::command]
fn cancel_search(search_id: String, state: State<'_, AppState>) -> Result<(), String> {
    if let Some(flag) = state.search_cancels.lock().unwrap().get(&search_id) {
        flag.store(true, Ordering::Relaxed);
    }
    Ok(())
}

#[tauri::command]
fn get_histogram(
    tab_id: String,
    buckets: usize,
    state: State<'_, AppState>,
) -> Result<Vec<HistogramBucket>, String> {
    let engine = state.get_engine(&tab_id)?;
    Ok(compute_histogram(
        &engine.index,
        engine.custom_formats.as_deref(),
        buckets,
        100_000,
    ))
}

#[tauri::command]
fn jump_to_time(
    tab_id: String,
    time_str: String,
    state: State<'_, AppState>,
) -> Result<Option<u64>, String> {
    let engine = state.get_engine(&tab_id)?;
    let target_ms = parse_timestamp_ms(&time_str)
        .ok_or_else(|| format!("could not parse timestamp: {time_str}"))?;
    Ok(core_jump_to_time(
        &engine.index,
        engine.custom_formats.as_deref(),
        target_ms,
    ))
}

#[tauri::command]
fn get_clusters(
    tab_id: String,
    max_lines: usize,
    threshold: f64,
    state: State<'_, AppState>,
) -> Result<Vec<PatternCluster>, String> {
    let engine = state.get_engine(&tab_id)?;
    Ok(cluster_patterns(
        &engine.index,
        engine.custom_formats.as_deref(),
        max_lines,
        threshold,
    ))
}

#[tauri::command]
fn toggle_follow(
    tab_id: String,
    enabled: bool,
    on_update: Channel<IndexStats>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut handles = state.follow_handles.lock().unwrap();
    if let Some(old) = handles.remove(&tab_id) {
        old.stop();
    }
    if enabled {
        let engine = state.get_engine(&tab_id)?;
        let handle = FollowHandle::start(engine.index.clone(), move |stats| {
            let _ = on_update.send(stats);
        })
        .map_err(|e| e.to_string())?;
        handles.insert(tab_id, handle);
    }
    Ok(())
}

#[tauri::command]
fn export_filtered(
    tab_id: String,
    out_path: String,
    format: String,
    query: String,
    redact: bool,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    let engine = state.get_engine(&tab_id)?;
    let req = SearchRequest {
        query,
        mode: SearchMode::Query,
        case_sensitive: false,
        levels: vec![],
        start_time_ms: None,
        end_time_ms: None,
        max_hits: 100_000,
    };
    let cancel = AtomicBool::new(false);
    let mut rows = Vec::new();
    search_index(
        &engine.index,
        &req,
        engine.custom_formats.as_deref(),
        &cancel,
        |batch| {
            for hit in batch {
                rows.push(ExportRow {
                    line_number: hit.line_number,
                    raw: hit.raw.clone(),
                    parsed: hit.parsed.clone(),
                });
            }
        },
    )
    .map_err(|e| e.to_string())?;

    let fmt = if format == "csv" {
        ExportFormat::Csv
    } else {
        ExportFormat::Jsonl
    };
    let redact_cfg = if redact {
        RedactConfig::all()
    } else {
        RedactConfig::default()
    };
    let file = File::create(&out_path).map_err(|e| e.to_string())?;
    write_export(file, &rows, fmt, &redact_cfg).map_err(|e| e.to_string())?;
    Ok(rows.len())
}

#[tauri::command]
fn add_bookmark(
    file_path: String,
    line_number: u64,
    note: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .store
        .lock()
        .unwrap()
        .add_bookmark(&file_path, line_number, &note)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn remove_bookmark(
    file_path: String,
    line_number: u64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .store
        .lock()
        .unwrap()
        .remove_bookmark(&file_path, line_number)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_bookmarks(file_path: String, state: State<'_, AppState>) -> Result<Vec<Bookmark>, String> {
    state
        .store
        .lock()
        .unwrap()
        .list_bookmarks(&file_path)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_recent_files(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    state
        .store
        .lock()
        .unwrap()
        .list_recent_files(10)
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_local_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir());
            let db_path = data_dir.join("loglens.db");
            let state = AppState::new(db_path).expect("failed to initialize local sqlite store");
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            open_file,
            close_file,
            get_lines,
            start_search,
            cancel_search,
            get_histogram,
            jump_to_time,
            get_clusters,
            toggle_follow,
            export_filtered,
            add_bookmark,
            remove_bookmark,
            list_bookmarks,
            list_recent_files,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
