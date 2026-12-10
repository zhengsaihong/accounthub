use std::sync::Mutex;
use tauri::State;

use crate::models::account::{SortPreference, Account};
use crate::services::{AccountScanService, ChromeLaunchService, UsageStats};
use crate::services::account_scan::ScanResult;

/// Shared application state across commands
pub struct AppState {
    pub usage_stats: Mutex<UsageStats>,
    pub last_scan: Mutex<Option<ScanResult>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            usage_stats: Mutex::new(UsageStats::load()),
            last_scan: Mutex::new(None),
        }
    }
}

/// Scan Chrome profiles — returns full scan result with accounts and channel status
#[tauri::command]
pub async fn scan_accounts(
    force: bool,
    state: State<'_, AppState>,
) -> Result<ScanResult, String> {
    let result = tauri::async_runtime::spawn_blocking(move || {
        if force {
            AccountScanService::scan()
        } else {
            AccountScanService::scan_or_load_cached(false)
        }
    })
    .await
    .map_err(|e| e.to_string())?;

    // Store in state
    if let Ok(mut last) = state.last_scan.lock() {
        *last = Some(ScanResult {
            accounts: result.accounts.clone(),
            ready_channels: result.ready_channels.clone(),
            failed_channels: result.failed_channels.clone(),
            blocked_channels: result.blocked_channels.clone(),
            errors: result.errors.clone(),
        });
    }

    Ok(result)
}

/// Launch a Chrome account by ID
#[tauri::command]
pub async fn launch_account(
    account_id: String,
    url: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    // Find account from last scan
    let account = {
        let last = state.last_scan.lock().map_err(|e| e.to_string())?;
        last.as_ref()
            .and_then(|s| s.accounts.iter().find(|a| a.id == account_id).cloned())
    };

    let account = account.ok_or_else(|| format!("Account not found: {}", account_id))?;

    // Record launch
    if let Ok(mut stats) = state.usage_stats.lock() {
        stats.record_launch(&account_id);
    }

    // Launch in background (non-blocking)
    tauri::async_runtime::spawn_blocking(move || {
        ChromeLaunchService::launch(&account, url.as_deref())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

/// Get usage statistics for all accounts
#[tauri::command]
pub fn get_usage_stats(state: State<'_, AppState>) -> Result<UsageStats, String> {
    state
        .usage_stats
        .lock()
        .map(|s| s.clone())
        .map_err(|e| e.to_string())
}

/// Check if accessibility permission is available
#[tauri::command]
pub fn check_accessibility_permission() -> bool {
    #[cfg(target_os = "macos")]
    {
        crate::platforms::macos::has_accessibility_permission()
    }

    #[cfg(target_os = "windows")]
    {
        crate::platforms::windows::has_accessibility_permission()
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        false
    }
}

/// Open system accessibility settings
#[tauri::command]
pub fn open_accessibility_settings() {
    #[cfg(target_os = "macos")]
    crate::platforms::macos::open_accessibility_settings();

    #[cfg(target_os = "windows")]
    crate::platforms::windows::open_accessibility_settings();
}

/// Detect which Chrome profiles have open windows for a channel
#[tauri::command]
pub async fn detect_open_windows(
    channel_id: String,
) -> Result<Vec<String>, String> {
    use crate::models::ChromeChannel;

    let channel = match channel_id.as_str() {
        "stable" => ChromeChannel::Stable,
        "beta" => ChromeChannel::Beta,
        "dev" => ChromeChannel::Dev,
        "canary" => ChromeChannel::Canary,
        _ => return Err(format!("Unknown channel: {}", channel_id)),
    };

    let result = tauri::async_runtime::spawn_blocking(move || {
        ChromeLaunchService::detect_open_windows(&channel)
    })
    .await
    .map_err(|e| e.to_string())?;

    Ok(result)
}

/// Get all sort preference options
#[tauri::command]
pub fn get_sort_preferences() -> Vec<serde_json::Value> {
    SortPreference::all_cases()
        .iter()
        .map(|p| serde_json::json!({
            "value": p,
            "label": p.label()
        }))
        .collect()
}
