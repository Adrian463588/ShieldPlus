#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(test)]
mod ai_tests;
mod assistant;
mod backend;
mod ollama;
mod pipe_client;

use std::sync::atomic::Ordering;

use shieldplus_contracts::{
    ipc::ServiceOperation,
    scan::{ScanMode, ScanRequest},
};
use tauri::{
    Emitter, Manager, WindowEvent,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

fn parse_cli_scan_target() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--scan-target" {
            return args.next().filter(|s| !s.trim().is_empty());
        }
    }
    None
}

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, "open", "Open ShieldPlus", true, None::<&str>)?;
    let quick_item = MenuItem::with_id(app, "quick_scan", "Quick scan", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(
        app,
        "quit",
        "Exit UI (keep protection service running)",
        true,
        None::<&str>,
    )?;
    let menu = Menu::with_items(app, &[&open_item, &quick_item, &quit_item])?;

    let mut tray = TrayIconBuilder::with_id("shieldplus-tray")
        .menu(&menu)
        .tooltip("ShieldPlus")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main_window(app),
            "quick_scan" => {
                show_main_window(app);
                let _ = std::thread::spawn(|| {
                    let _ = pipe_client::start_local_session_service();
                    let _ = pipe_client::call_service(
                        &ServiceOperation::StartScan {
                            request: ScanRequest {
                                mode: ScanMode::Quick,
                                targets: Vec::new(),
                                use_smart_cache: false,
                            },
                        },
                        std::time::Duration::from_secs(3),
                    );
                });
                let _ = app.emit("shieldplus://navigate", "/scan");
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray_icon, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray_icon.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

#[allow(clippy::too_many_lines)]
fn main() -> tauri::Result<()> {
    let initial_target = parse_cli_scan_target();

    tauri::Builder::default()
        .manage(backend::AppState::new(initial_target))
        .setup(|app| {
            setup_tray(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event
                && let Some(state) = window.try_state::<backend::AppState>()
                && state.close_to_tray.load(Ordering::Relaxed)
            {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            backend::get_runtime_status,
            backend::start_local_session,
            backend::take_pending_scan_target,
            backend::get_last_scan,
            backend::get_active_scan,
            backend::get_active_scans,
            backend::list_scan_drives,
            backend::pick_scan_targets,
            backend::pick_offline_bundle,
            backend::get_scan_history,
            backend::get_scan_report,
            backend::export_scan_report,
            backend::start_scan,
            backend::start_scan_job,
            backend::start_quick_scan,
            backend::pause_scan,
            backend::resume_scan,
            backend::cancel_scan,
            backend::list_quarantine,
            backend::quarantine_file,
            backend::restore_quarantine,
            backend::delete_quarantine,
            backend::list_exclusions,
            backend::add_exclusion,
            backend::remove_exclusion,
            backend::get_update_status,
            backend::check_updates,
            backend::run_all_updates,
            backend::run_freshclam_update,
            backend::install_app_update,
            backend::import_offline_bundle,
            backend::rollback_engine_generation,
            backend::get_protection_overview,
            backend::set_monitoring_enabled,
            backend::trigger_monitoring_reconcile,
            backend::set_usb_policy,
            backend::scan_removable_device,
            backend::save_schedule,
            backend::delete_schedule,
            backend::set_resource_profile,
            backend::set_behavioral_monitoring,
            backend::dismiss_behavioral_alert,
            backend::remediate_behavioral_alert,
            backend::get_network_overview,
            backend::apply_firewall_rule,
            backend::delete_firewall_rule,
            backend::rollback_firewall_rules,
            backend::enable_firewall_profile,
            backend::set_dns_protection,
            backend::add_dns_rule,
            backend::remove_dns_rule,
            backend::get_privacy_overview,
            backend::set_parental_policy,
            backend::preview_cleanup,
            backend::execute_cleanup,
            backend::analyze_storage,
            backend::list_startup_items,
            backend::set_startup_item_enabled,
            backend::preview_shred,
            backend::execute_shred,
            backend::check_windows_updates,
            backend::list_drivers,
            backend::list_activity_events,
            backend::export_activity_events,
            backend::list_notifications,
            backend::mark_notification_read,
            backend::get_settings,
            backend::update_settings,
            backend::get_diagnostics,
            backend::get_advanced_security_overview,
            backend::approve_integrity_baseline,
            backend::remove_integrity_baseline,
            backend::check_integrity_baselines,
            backend::configure_canary_dir,
            backend::inspect_file_static,
            backend::preview_cleanup_with_options,
            backend::empty_recycle_bin,
            backend::get_hardware_metrics,
            backend::list_installed_software,
            backend::ollama_discover,
            backend::ollama_warm_model,
            backend::ollama_probe_cloud,
            backend::ollama_pull_model,
            backend::ollama_cancel_active,
            backend::assistant_chat,
            backend::assistant_execute_action
        ])
        .run(tauri::generate_context!())
}
