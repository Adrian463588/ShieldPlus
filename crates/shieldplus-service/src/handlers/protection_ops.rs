use std::sync::Arc;

use shieldplus_contracts::{
    ipc::{ServiceOperation, ServiceReply, SettingsPatch},
    protection::{
        BehavioralAlertStatus, MonitoringStatus, OnAccessCapability, OnAccessStatus,
        ProtectionOverview,
    },
    scan::{ApiError, ApiErrorCode, ScanEngine, ScanMode, ScanRequest},
};
use shieldplus_windows::fs::enumerate_removable_volumes;
use uuid::Uuid;

use super::map_storage_err;
use crate::{
    monitors::{apply_monitoring_state, compute_next_run_utc},
    state::{ServiceContext, now_unix_seconds},
};

/// Dispatches monitoring, USB storage, scheduler, resource profile, and behavioral alert actions.
///
/// # Errors
/// Returns `ApiError` on revision conflict, invalid targets, or lock failure.
#[allow(clippy::too_many_lines)]
pub fn handle(ctx: &Arc<ServiceContext>, op: ServiceOperation) -> Result<ServiceReply, ApiError> {
    match op {
        ServiceOperation::GetProtectionOverview => Ok(ServiceReply::ProtectionOverview(Box::new(
            build_protection_overview(ctx)?,
        ))),
        ServiceOperation::SetMonitoringEnabled {
            enabled,
            expected_revision,
        } => {
            ctx.storage
                .update_settings(
                    &SettingsPatch {
                        monitoring_enabled: Some(enabled),
                        ..SettingsPatch::default()
                    },
                    expected_revision,
                )
                .map_err(map_storage_err)?;
            apply_monitoring_state(ctx, enabled, Vec::new());
            ctx.log_event(
                "monitoring",
                "info",
                if enabled {
                    "User-mode monitoring enabled"
                } else {
                    "User-mode monitoring disabled"
                },
                "Updated ReadDirectoryChangesW folder monitoring state.",
            );
            Ok(ServiceReply::ProtectionOverview(Box::new(
                build_protection_overview(ctx)?,
            )))
        }
        ServiceOperation::TriggerMonitoringReconcile => {
            let progress = ctx
                .start_background_scan(ScanRequest {
                    mode: ScanMode::Quick,
                    targets: Vec::new(),
                    use_smart_cache: true,
                })
                .map_err(|msg| ApiError {
                    code: ApiErrorCode::Busy,
                    message: msg,
                })?;
            if let Ok(mut guard) = ctx.monitor.lock() {
                guard.coverage_gap = false;
            }
            Ok(ServiceReply::MaybeScanProgress(Some(progress)))
        }
        ServiceOperation::SetUsbPolicy { policy } => {
            let current = ctx.storage.get_settings().map_err(map_storage_err)?;
            let updated = ctx
                .storage
                .update_settings(
                    &SettingsPatch {
                        usb_policy: Some(policy),
                        ..SettingsPatch::default()
                    },
                    current.revision,
                )
                .map_err(map_storage_err)?;
            ctx.log_event(
                "usb",
                "info",
                "Removable drive policy updated",
                &format!("Set USB scan behavior to {:?}", updated.usb_policy),
            );
            Ok(ServiceReply::Settings(updated))
        }
        ServiceOperation::ScanRemovableDevice { volume_id } => {
            let devices = enumerate_removable_volumes();
            let Some(dev) = devices.into_iter().find(|d| {
                d.volume_id == volume_id || d.mount_point.eq_ignore_ascii_case(&volume_id)
            }) else {
                return Err(ApiError {
                    code: ApiErrorCode::InvalidInput,
                    message: format!("Removable volume '{volume_id}' is not connected."),
                });
            };
            let progress = ctx
                .start_background_scan(ScanRequest {
                    mode: ScanMode::Removable,
                    targets: vec![dev.mount_point],
                    use_smart_cache: false,
                })
                .map_err(|msg| ApiError {
                    code: ApiErrorCode::Busy,
                    message: msg,
                })?;
            Ok(ServiceReply::MaybeScanProgress(Some(progress)))
        }
        ServiceOperation::SaveSchedule { mut schedule } => {
            if schedule.name.trim().is_empty() {
                return Err(ApiError {
                    code: ApiErrorCode::InvalidInput,
                    message: "Schedule name is required.".to_owned(),
                });
            }
            if schedule.id.trim().is_empty() {
                schedule.id = format!("sched-{}", Uuid::new_v4());
            }
            if schedule.next_run_unix_seconds == 0 {
                schedule.next_run_unix_seconds =
                    compute_next_run_utc(&schedule, now_unix_seconds());
            }
            ctx.storage
                .upsert_schedule(&schedule)
                .map_err(map_storage_err)?;
            let list = ctx.storage.list_schedules().map_err(map_storage_err)?;
            Ok(ServiceReply::Schedules(list))
        }
        ServiceOperation::DeleteSchedule { id } => {
            ctx.storage.delete_schedule(&id).map_err(map_storage_err)?;
            let list = ctx.storage.list_schedules().map_err(map_storage_err)?;
            Ok(ServiceReply::Schedules(list))
        }
        ServiceOperation::SetResourceProfile { profile } => {
            let current = ctx.storage.get_settings().map_err(map_storage_err)?;
            let updated = ctx
                .storage
                .update_settings(
                    &SettingsPatch {
                        resource_profile: Some(profile),
                        ..SettingsPatch::default()
                    },
                    current.revision,
                )
                .map_err(map_storage_err)?;
            Ok(ServiceReply::Settings(updated))
        }
        ServiceOperation::SetBehavioralMonitoring { enabled } => {
            let current = ctx.storage.get_settings().map_err(map_storage_err)?;
            let updated = ctx
                .storage
                .update_settings(
                    &SettingsPatch {
                        ransomware_monitoring_enabled: Some(enabled),
                        ..SettingsPatch::default()
                    },
                    current.revision,
                )
                .map_err(map_storage_err)?;
            Ok(ServiceReply::Settings(updated))
        }
        ServiceOperation::DismissBehavioralAlert { id } => {
            ctx.storage
                .update_behavioral_alert_status(&id, BehavioralAlertStatus::Dismissed)
                .map_err(map_storage_err)?;
            let list = ctx
                .storage
                .list_behavioral_alerts()
                .map_err(map_storage_err)?;
            Ok(ServiceReply::BehavioralAlerts(list))
        }
        ServiceOperation::RemediateBehavioralAlert {
            id,
            quarantine_target,
        } => remediate_alert(ctx, &id, quarantine_target),
        _ => Err(ApiError {
            code: ApiErrorCode::Internal,
            message: "Unrouted protection operation".to_owned(),
        }),
    }
}

fn remediate_alert(
    ctx: &Arc<ServiceContext>,
    id: &str,
    quarantine_target: bool,
) -> Result<ServiceReply, ApiError> {
    let alerts = ctx
        .storage
        .list_behavioral_alerts()
        .map_err(map_storage_err)?;
    let Some(alert) = alerts.into_iter().find(|a| a.id == id) else {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: format!("Alert '{id}' was not found."),
        });
    };
    if quarantine_target && let Some(target_path) = &alert.target_path {
        let path = std::path::PathBuf::from(target_path);
        if path.is_file() {
            ctx.quarantine
                .quarantine_file(&ctx.storage, &path, ScanEngine::YaraX, &alert.evidence)
                .map_err(|e| ApiError {
                    code: ApiErrorCode::InvalidInput,
                    message: format!("Unable to quarantine alert target: {e}"),
                })?;
        }
    }
    ctx.storage
        .update_behavioral_alert_status(id, BehavioralAlertStatus::Quarantined)
        .map_err(map_storage_err)?;
    ctx.log_event(
        "behavioral",
        "info",
        "Behavioral alert remediated",
        &format!("Remediated alert {id}"),
    );
    let updated = ctx
        .storage
        .list_behavioral_alerts()
        .map_err(map_storage_err)?;
    Ok(ServiceReply::BehavioralAlerts(updated))
}

fn build_protection_overview(ctx: &Arc<ServiceContext>) -> Result<ProtectionOverview, ApiError> {
    let settings = ctx.storage.get_settings().map_err(map_storage_err)?;
    let telemetry = ctx.monitor.lock().map_err(|_| ApiError {
        code: ApiErrorCode::Internal,
        message: "Monitor telemetry lock failed".to_owned(),
    })?;
    let monitoring = MonitoringStatus {
        enabled: settings.monitoring_enabled,
        active: telemetry.active,
        watched_paths: telemetry.watched_paths.clone(),
        queued_events: telemetry.queued_events,
        processed_events: telemetry.processed_events,
        overflow_reconciliations: telemetry.overflow_reconciliations,
        coverage_gap: telemetry.coverage_gap,
        last_event_unix_seconds: telemetry.last_event_unix_seconds,
        enforcement_note: "User-mode ReadDirectoryChangesW event monitoring; kernel pre-execution blocking is unavailable without a signed minifilter driver.".to_owned(),
        policy_revision: settings.revision,
    };
    drop(telemetry);

    let (resource_profile, on_battery, fullscreen_detected) = ctx.effective_resource_profile();
    let devices = enumerate_removable_volumes();
    let schedules = ctx.storage.list_schedules().map_err(map_storage_err)?;
    let behavioral_alerts = ctx
        .storage
        .list_behavioral_alerts()
        .map_err(map_storage_err)?;

    Ok(ProtectionOverview {
        monitoring,
        usb_policy: settings.usb_policy,
        devices,
        schedules,
        resource_profile,
        on_battery,
        fullscreen_detected,
        behavioral_monitoring_enabled: settings.ransomware_monitoring_enabled,
        behavioral_alerts,
        on_access: OnAccessCapability {
            status: OnAccessStatus::Blocked,
            driver_signed: false,
            hvci_compatible: false,
            reason: "Windows kernel filesystem minifilter requires EV Authenticode / WHQL attestation signing and dedicated kernel driver review.".to_owned(),
        },
    })
}
