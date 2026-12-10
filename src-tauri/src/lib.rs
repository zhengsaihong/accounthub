mod models;
mod services;
mod platforms;
mod ipc;

use ipc::{AppState, scan_accounts, launch_account, get_usage_stats,
           check_accessibility_permission, open_accessibility_settings,
           detect_open_windows, get_sort_preferences};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Debug)
                        .build(),
                )?;
            }
            Ok(())
        })
        .manage(AppState::default())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            scan_accounts,
            launch_account,
            get_usage_stats,
            check_accessibility_permission,
            open_accessibility_settings,
            detect_open_windows,
            get_sort_preferences,
        ])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
