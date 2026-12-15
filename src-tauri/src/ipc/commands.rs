use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::async_runtime::{Mutex as AsyncMutex, spawn_blocking};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::locale::{platform_name, prefers_chinese};
use crate::models::chrome_channel::{ChromeChannel, is_valid_chrome_folder};
use crate::services::account_scan::{self, ScanResult};
use crate::services::chrome_launch;
use crate::services::store::{Config, save_json, valid_sort_preference};
use crate::services::usage_stats::{self, AccountCheck, UsageStats};

pub struct AppState {
    pub usage: Mutex<UsageStats>,
    pub checks: Mutex<BTreeMap<String, AccountCheck>>,
    pub config: Mutex<Config>,
    library: AsyncMutex<Option<ScanResult>>,
}

impl AppState {
    pub fn load() -> Self {
        Self {
            usage: Mutex::new(UsageStats::load()),
            checks: Mutex::new(usage_stats::load_checks()),
            config: Mutex::new(Config::load()),
            library: AsyncMutex::new(None),
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|error| error.into_inner())
}

fn on_main<T: Send + 'static>(
    app: &AppHandle,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, String> {
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    app.run_on_main_thread(move || {
        let _ = tx.send(work());
    })
    .map_err(|error| error.to_string())?;
    rx.recv().map_err(|error| error.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppMeta {
    pub platform: &'static str,
    pub version: &'static str,
    pub setup_complete: bool,
    pub accessibility_required: bool,
    pub accessibility_granted: bool,
    pub sort_preference: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    pub accounts: Vec<crate::models::account::Account>,
    pub ready_channels: Vec<ChromeChannel>,
    pub failed_channels: Vec<ChromeChannel>,
    pub blocked_channels: Vec<ChromeChannel>,
    pub open_account_ids: Vec<String>,
    pub unavailable_window_channels: Vec<ChromeChannel>,
    pub accessibility_granted: bool,
    pub setup_complete: bool,
    pub sort_preference: String,
}

#[tauri::command]
pub fn app_meta(state: State<'_, AppState>) -> AppMeta {
    let config = lock(&state.config);
    AppMeta {
        platform: platform_name(),
        version: env!("CARGO_PKG_VERSION"),
        setup_complete: config.setup_complete,
        accessibility_required: crate::platforms::accessibility_required(),
        accessibility_granted: crate::platforms::has_accessibility_permission(),
        sort_preference: config.sort_preference.clone(),
    }
}

#[tauri::command]
pub fn set_sort_preference(state: State<'_, AppState>, preference: String) -> Result<(), String> {
    if !valid_sort_preference(&preference) {
        return Err("invalid-sort".into());
    }
    lock(&state.config).update(|config| config.sort_preference = preference)
}

#[tauri::command]
pub fn cached_accounts() -> Vec<crate::models::account::Account> {
    account_scan::cached_accounts()
}

#[tauri::command]
pub async fn scan_accounts(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<LibrarySnapshot, String> {
    // Both webviews can request a scan. Serialize cache writes and snapshot publication.
    let mut library = state.library.lock().await;
    let config = lock(&state.config).clone();
    let current = library.as_ref().map(|scan| scan.accounts.clone());
    let scan = spawn_blocking(move || {
        let previous = current.unwrap_or_else(account_scan::cached_accounts);
        let selected = config.chrome_folder;
        let grant = match config.chrome_bookmark.as_deref() {
            Some(bytes) => crate::services::access::open_saved(bytes),
            None => selected.clone().map(crate::services::access::plain),
        };
        let selected = grant
            .as_ref()
            .map(|item| item.path().to_path_buf())
            .or(selected);
        account_scan::scan(&previous, selected.as_deref())
    })
    .await
    .map_err(|error| error.to_string())?;
    *library = Some(scan.clone());
    drop(library);
    finish_scan(&app, &state, scan)
}

fn finish_scan(
    app: &AppHandle,
    state: &AppState,
    scan: ScanResult,
) -> Result<LibrarySnapshot, String> {
    let accounts = scan.accounts.clone();
    let ready = scan.ready_channels.clone();
    let (open_account_ids, unavailable_window_channels, accessibility_granted) =
        on_main(app, move || {
            let mut open_account_ids = Vec::new();
            let mut unavailable = Vec::new();
            for channel in ready {
                let profiles: Vec<_> = accounts
                    .iter()
                    .filter(|account| account.channel == channel)
                    .cloned()
                    .collect();
                match crate::platforms::open_account_ids(channel, &profiles) {
                    Some(ids) => open_account_ids.extend(ids),
                    None => unavailable.push(channel),
                }
            }
            (
                open_account_ids,
                unavailable,
                crate::platforms::has_accessibility_permission(),
            )
        })?;
    let config = lock(&state.config);
    Ok(LibrarySnapshot {
        accounts: scan.accounts,
        ready_channels: scan.ready_channels,
        failed_channels: scan.failed_channels,
        blocked_channels: scan.blocked_channels,
        open_account_ids,
        unavailable_window_channels,
        accessibility_granted,
        setup_complete: config.setup_complete,
        sort_preference: config.sort_preference.clone(),
    })
}

#[tauri::command]
pub async fn launch_account(
    app: AppHandle,
    state: State<'_, AppState>,
    account_id: String,
    url: Option<String>,
) -> Result<(), String> {
    let library = state.library.lock().await;
    let scan = library.as_ref().ok_or("channel-not-ready")?;
    let account = scan
        .accounts
        .iter()
        .find(|account| account.id == account_id)
        .cloned()
        .ok_or_else(|| "account-not-found".to_string())?;
    let ready = scan.ready_channels.contains(&account.channel);
    drop(library);
    let url = url.filter(|value| !value.is_empty());
    on_main(&app, move || {
        chrome_launch::launch(&account, url.as_deref(), ready)
    })?
    .map_err(|error| error.code())?;
    lock(&state.usage).record_launch(&account_id);
    Ok(())
}

#[tauri::command]
pub fn get_usage_stats(state: State<'_, AppState>) -> UsageStats {
    lock(&state.usage).clone()
}

#[tauri::command]
pub fn get_account_checks(state: State<'_, AppState>) -> BTreeMap<String, AccountCheck> {
    lock(&state.checks).clone()
}

#[tauri::command]
pub fn record_account_check(
    state: State<'_, AppState>,
    key: String,
    result: String,
) -> Result<BTreeMap<String, AccountCheck>, String> {
    if !usage_stats::valid_check_result(&result) {
        return Err("invalid-check".into());
    }
    let date = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0);
    let mut checks = lock(&state.checks);
    let mut next = checks.clone();
    next.insert(key, AccountCheck { result, date });
    save_json("checks.json", &next)?;
    *checks = next.clone();
    Ok(next)
}

#[tauri::command]
pub fn complete_setup(state: State<'_, AppState>) -> Result<(), String> {
    lock(&state.config).update(|config| config.setup_complete = true)
}

#[tauri::command]
pub async fn choose_chrome_folder(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let zh = prefers_chinese();
    let title = if zh {
        "选择文件夹"
    } else {
        "Select Folder"
    }
    .to_string();
    let invalid = (if cfg!(target_os = "windows") {
        if zh {
            "请选择 %LOCALAPPDATA%\\Google 中的 Chrome 文件夹，或直接选择 Google 文件夹。"
        } else {
            "Select a Chrome data folder under %LOCALAPPDATA%\\Google, or select the Google folder."
        }
    } else if zh {
        "请选择 ~/Library/Application Support/Google/ 中的 Chrome 文件夹，或直接选择 Google 文件夹。"
    } else {
        "Select a Chrome data folder under ~/Library/Application Support/Google/."
    })
    .to_string();
    let start = lock(&state.config)
        .chrome_folder
        .clone()
        .or_else(ChromeChannel::google_root);
    let chosen = spawn_blocking(move || -> Result<Option<std::path::PathBuf>, String> {
        loop {
            let mut dialog = app.dialog().file().set_title(&title);
            if let Some(start) = &start {
                dialog = dialog.set_directory(start);
            }
            let Some(picked) = dialog.blocking_pick_folder() else {
                return Ok(None);
            };
            let path = picked.into_path().map_err(|error| error.to_string())?;
            if is_valid_chrome_folder(&path) {
                return Ok(Some(path));
            }
            app.dialog()
                .message(&invalid)
                .title("AccountHub")
                .blocking_show();
        }
    })
    .await
    .map_err(|error| error.to_string())??;
    let Some(path) = chosen else {
        return Ok(false);
    };
    let bookmark = crate::services::access::remember(&path);
    lock(&state.config).update(|config| {
        config.chrome_folder = Some(path);
        config.chrome_bookmark = bookmark;
    })?;
    Ok(true)
}

#[tauri::command]
pub fn open_accessibility_settings() {
    crate::platforms::open_accessibility_settings();
}

#[tauri::command]
pub fn open_file_settings() {
    crate::platforms::open_file_settings();
}

#[tauri::command]
pub fn show_main_window(app: AppHandle) {
    crate::shell::show_main(&app);
}

#[tauri::command]
pub fn hide_compact_window(app: AppHandle) {
    crate::shell::hide_compact(&app);
}
