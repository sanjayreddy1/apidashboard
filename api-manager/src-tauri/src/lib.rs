pub mod models;
pub mod providers;
pub mod storage;

use models::{ApiKeyRecord, DashboardSummary, ProviderKind, UsageSnapshot};
use providers::probe_api_key;
use std::path::PathBuf;
use std::sync::Mutex;
use storage::ApiStore;
use tauri::{Manager, State};

pub struct AppState {
    store: Mutex<ApiStore>,
}

impl AppState {
    fn new(db_path: PathBuf) -> Result<Self, String> {
        let store = ApiStore::open(&db_path).map_err(|e| e.to_string())?;
        Ok(Self {
            store: Mutex::new(store),
        })
    }
}

#[tauri::command]
async fn add_api_key(
    name: String,
    provider: ProviderKind,
    secret_key: String,
    base_url: Option<String>,
    state: State<'_, AppState>,
) -> Result<ApiKeyRecord, String> {
    let key_id = {
        let store = state.store.lock().unwrap();
        store
            .add_key(
                name.trim(),
                provider,
                secret_key.trim(),
                base_url.as_deref().filter(|s| !s.trim().is_empty()),
            )
            .map_err(|e| e.to_string())?
    };

    // Immediately access the newly added API key and record its usage/status
    let (status, snap) = probe_api_key(
        key_id,
        provider,
        secret_key.trim(),
        base_url.as_deref().filter(|s| !s.trim().is_empty()),
    )
    .await;

    {
        let store = state.store.lock().unwrap();
        store
            .record_usage(key_id, &status, &snap)
            .map_err(|e| e.to_string())?;
        let mut keys = store.list_keys().map_err(|e| e.to_string())?;
        keys.retain(|k| k.id == key_id);
        keys.into_iter()
            .next()
            .ok_or_else(|| "failed to load created key".to_string())
    }
}

#[tauri::command]
fn list_api_keys(state: State<'_, AppState>) -> Result<Vec<ApiKeyRecord>, String> {
    state
        .store
        .lock()
        .unwrap()
        .list_keys()
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_api_key(key_id: i64, state: State<'_, AppState>) -> Result<(), String> {
    state
        .store
        .lock()
        .unwrap()
        .delete_key(key_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn refresh_key_usage(key_id: i64, state: State<'_, AppState>) -> Result<UsageSnapshot, String> {
    let creds = {
        state
            .store
            .lock()
            .unwrap()
            .get_key_credentials(key_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("key {key_id} not found"))?
    };

    let (status, snap) = probe_api_key(key_id, creds.0, &creds.1, creds.2.as_deref()).await;
    state
        .store
        .lock()
        .unwrap()
        .record_usage(key_id, &status, &snap)
        .map_err(|e| e.to_string())?;
    Ok(snap)
}

#[tauri::command]
async fn refresh_all_keys(state: State<'_, AppState>) -> Result<Vec<ApiKeyRecord>, String> {
    let ids = {
        state
            .store
            .lock()
            .unwrap()
            .list_key_ids()
            .map_err(|e| e.to_string())?
    };

    for id in ids {
        let creds = {
            state
                .store
                .lock()
                .unwrap()
                .get_key_credentials(id)
                .map_err(|e| e.to_string())?
        };
        if let Some((provider, secret, base_url)) = creds {
            let (status, snap) = probe_api_key(id, provider, &secret, base_url.as_deref()).await;
            let _ = state.store.lock().unwrap().record_usage(id, &status, &snap);
        }
    }

    state
        .store
        .lock()
        .unwrap()
        .list_keys()
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_usage_history(key_id: i64, state: State<'_, AppState>) -> Result<Vec<UsageSnapshot>, String> {
    state
        .store
        .lock()
        .unwrap()
        .get_usage_history(key_id, 25)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_dashboard_summary(state: State<'_, AppState>) -> Result<DashboardSummary, String> {
    state
        .store
        .lock()
        .unwrap()
        .dashboard_summary()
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
            let db_path = data_dir.join("apipulse.db");
            let state = AppState::new(db_path).expect("failed to initialize ApiPulse SQLite store");
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            add_api_key,
            list_api_keys,
            delete_api_key,
            refresh_key_usage,
            refresh_all_keys,
            get_usage_history,
            get_dashboard_summary,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ApiPulse");
}
