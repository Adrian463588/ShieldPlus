mod backend;

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .manage(backend::AppState::new())
        .invoke_handler(tauri::generate_handler![
            backend::get_runtime_status,
            backend::get_last_scan,
            backend::start_quick_scan,
            backend::cancel_scan
        ])
        .run(tauri::generate_context!())
}
