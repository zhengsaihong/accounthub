#[cfg(target_os = "macos")]
#[macro_use]
extern crate objc;

mod ipc;
mod locale;
mod models;
mod platforms;
mod services;
mod shell;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .manage(ipc::AppState::load())
        .setup(|app| {
            shell::install(app)?;
            Ok(())
        })
        .on_menu_event(shell::on_menu_event)
        .on_window_event(shell::on_window_event)
        .invoke_handler(tauri::generate_handler![
            ipc::commands::app_meta,
            ipc::commands::cached_accounts,
            ipc::commands::scan_accounts,
            ipc::commands::launch_account,
            ipc::commands::get_usage_stats,
            ipc::commands::get_account_checks,
            ipc::commands::record_account_check,
            ipc::commands::complete_setup,
            ipc::commands::choose_chrome_folder,
            ipc::commands::open_accessibility_settings,
            ipc::commands::open_file_settings,
            ipc::commands::show_main_window,
            ipc::commands::hide_compact_window,
            ipc::commands::set_sort_preference,
        ])
        .build(tauri::generate_context!())
        .expect("error while building AccountHub")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                shell::show_main(_app);
            }
        });
}
