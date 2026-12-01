mod backend;
mod scan_history;

use tauri::Manager;

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .setup(|app| {
            let database_path = app.path().app_data_dir().ok().and_then(|data_dir| {
                std::fs::create_dir_all(&data_dir)
                    .ok()
                    .map(|()| data_dir.join("scan-history.sqlite3"))
            });
            app.manage(backend::AppState::new(database_path.as_deref()));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            backend::get_runtime_status,
            backend::get_last_scan,
            backend::get_scan_history,
            backend::get_scan_report,
            backend::start_quick_scan,
            backend::cancel_scan
        ])
        .run(tauri::generate_context!())
}
