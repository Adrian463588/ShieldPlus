use std::{
    path::PathBuf,
    sync::{Arc, atomic::Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use shieldplus_contracts::{
    ipc::{DiagnosticsSnapshot, ServiceOperation, ServiceReply},
    scan::{ApiError, ApiErrorCode, ExclusionEntry, ExclusionKind, ScanEngine, ScanJobStatus},
};
use shieldplus_scanner::{
    bundles::{BundleVerifier, sha256_file_hex},
    clamav::discover_clamscan_executable,
    quarantine::QuarantineError,
    updater::UpdateError,
};
use shieldplus_storage::redact_sensitive_paths;
use shieldplus_windows::{fs::list_scan_drives, pipe::CallerIdentity};
use uuid::Uuid;

use super::map_storage_err;
use crate::state::ServiceContext;

/// Dispatches scan, quarantine, exclusion, update, and diagnostics operations.
///
/// # Errors
/// Returns `ApiError` on invalid input, missing targets, conflicts, or engine errors.
#[allow(clippy::too_many_lines)]
pub fn handle(
    ctx: &Arc<ServiceContext>,
    caller: &CallerIdentity,
    op: ServiceOperation,
) -> Result<ServiceReply, ApiError> {
    match op {
        ServiceOperation::GetRuntimeStatus => {
            Ok(ServiceReply::RuntimeStatus(Box::new(ctx.runtime_status())))
        }
        ServiceOperation::GetLastScan => {
            let report = ctx.storage.latest_scan_report().map_err(map_storage_err)?;
            Ok(ServiceReply::MaybeScanReport(report.map(Box::new)))
        }
        ServiceOperation::GetActiveScan => {
            let active = ctx
                .primary_active_scan()
                .map_err(|msg| internal_err(&msg))?;
            Ok(ServiceReply::MaybeScanProgress(active))
        }
        ServiceOperation::GetActiveScans => {
            let list = ctx.list_active_scans().map_err(|msg| internal_err(&msg))?;
            Ok(ServiceReply::ActiveScans(list))
        }
        ServiceOperation::ListScanDrives => Ok(ServiceReply::ScanDrives(list_scan_drives())),
        ServiceOperation::GetScanHistory { page } => {
            let hist = ctx
                .storage
                .list_scan_history(page)
                .map_err(map_storage_err)?;
            Ok(ServiceReply::ScanHistoryPage(hist))
        }
        ServiceOperation::GetScanReport { job_id } => {
            let report = ctx
                .storage
                .get_scan_report(&job_id)
                .map_err(map_storage_err)?;
            Ok(ServiceReply::MaybeScanReport(report.map(Box::new)))
        }
        ServiceOperation::ExportScanReport {
            job_id,
            redact_paths,
        } => {
            let Some(report) = ctx
                .storage
                .get_scan_report(&job_id)
                .map_err(map_storage_err)?
            else {
                return Err(ApiError {
                    code: ApiErrorCode::InvalidInput,
                    message: format!("Scan report '{job_id}' was not found."),
                });
            };
            let json = serde_json::to_string_pretty(&report)
                .map_err(|e| internal_err(&format!("Failed serializing report: {e}")))?;
            let text = if redact_paths {
                redact_sensitive_paths(&json)
            } else {
                json
            };
            Ok(ServiceReply::ExportedText(text))
        }
        ServiceOperation::StartScan { request } => {
            let progress = ctx.start_background_scan(request).map_err(|msg| ApiError {
                code: ApiErrorCode::Busy,
                message: msg,
            })?;
            Ok(ServiceReply::MaybeScanProgress(Some(progress)))
        }
        ServiceOperation::PauseScan { job_id } => toggle_scan_pause(ctx, &job_id, true),
        ServiceOperation::ResumeScan { job_id } => toggle_scan_pause(ctx, &job_id, false),
        ServiceOperation::CancelScan { job_id } => cancel_active_scan(ctx, &job_id),
        ServiceOperation::ListQuarantine => {
            let items = ctx.storage.list_quarantine().map_err(map_storage_err)?;
            Ok(ServiceReply::QuarantineItems(items))
        }
        ServiceOperation::QuarantineFile { path, signature } => {
            let target = PathBuf::from(&path);
            let sig = if signature.trim().is_empty() {
                "ManualQuarantine"
            } else {
                signature.trim()
            };
            let item = ctx
                .quarantine
                .quarantine_file(&ctx.storage, &target, ScanEngine::YaraX, sig)
                .map_err(map_quarantine_err)?;
            ctx.log_event(
                "quarantine",
                "high",
                "File moved to quarantine",
                &format!("Isolated {} ({})", item.original_path, item.signature),
            );
            Ok(ServiceReply::QuarantineItem(item))
        }
        ServiceOperation::RestoreQuarantine {
            id,
            conflict_policy,
        } => {
            let item = ctx
                .quarantine
                .restore_item(&ctx.storage, &id, conflict_policy)
                .map_err(map_quarantine_err)?;
            ctx.log_event(
                "quarantine",
                "medium",
                "Quarantined file restored",
                &format!(
                    "Restored {} to original location or safe copy.",
                    item.original_path
                ),
            );
            Ok(ServiceReply::QuarantineItem(item))
        }
        ServiceOperation::DeleteQuarantine { id, .. } => {
            ctx.quarantine
                .delete_item(&ctx.storage, &id)
                .map_err(map_quarantine_err)?;
            ctx.log_event(
                "quarantine",
                "info",
                "Quarantined file permanently deleted",
                &format!("Removed quarantined item {id}"),
            );
            Ok(ServiceReply::Ack)
        }
        ServiceOperation::ListExclusions => {
            let list = ctx.storage.list_exclusions().map_err(map_storage_err)?;
            Ok(ServiceReply::Exclusions(list))
        }
        ServiceOperation::AddExclusion {
            kind,
            value,
            reason,
            expected_revision,
        } => add_exclusion(ctx, caller, kind, &value, &reason, expected_revision),
        ServiceOperation::RemoveExclusion {
            id,
            expected_revision,
        } => {
            ctx.storage
                .remove_exclusion(&id, expected_revision)
                .map_err(map_storage_err)?;
            ctx.log_event(
                "policy",
                "info",
                "Scan exclusion removed",
                &format!("Removed exclusion {id}"),
            );
            let list = ctx.storage.list_exclusions().map_err(map_storage_err)?;
            Ok(ServiceReply::Exclusions(list))
        }
        ServiceOperation::GetUpdateStatus => {
            let clam = ctx.discover_clamav();
            let overview = ctx
                .updater
                .overview(&ctx.storage, clam.as_ref())
                .map_err(map_update_err)?;
            Ok(ServiceReply::UpdateStatus(overview))
        }
        ServiceOperation::CheckUpdates => {
            let clam = ctx.discover_clamav();
            let overview = ctx
                .updater
                .check_for_updates(&ctx.storage, clam.as_ref())
                .map_err(map_update_err)?;
            Ok(ServiceReply::UpdateStatus(overview))
        }
        ServiceOperation::RunAllUpdates => {
            let clam = ctx.discover_clamav();
            let overview = ctx
                .updater
                .run_all_updates(&ctx.storage, clam.as_ref())
                .map_err(map_update_err)?;
            ctx.log_event(
                "update",
                "info",
                "Update check & definitions refresh completed",
                "Verified online release metadata and refreshed available security channels.",
            );
            Ok(ServiceReply::UpdateStatus(overview))
        }
        ServiceOperation::RunFreshClamUpdate => {
            let clam = ctx.discover_clamav();
            let exe = clam
                .as_ref()
                .map(|c| c.executable().to_path_buf())
                .or_else(discover_clamscan_executable);
            ctx.updater
                .run_freshclam_update(&ctx.storage, exe.as_deref())
                .map_err(map_update_err)?;
            ctx.log_event(
                "update",
                "info",
                "ClamAV signature update completed",
                "Verified FreshClam signature staging and activated new database.",
            );
            let fresh_clam = ctx.discover_clamav();
            let overview = ctx
                .updater
                .overview(&ctx.storage, fresh_clam.as_ref())
                .map_err(map_update_err)?;
            Ok(ServiceReply::UpdateStatus(overview))
        }
        ServiceOperation::InstallAppUpdate { version, .. } => {
            let path = ctx
                .updater
                .stage_verified_app_installer(&ctx.storage, Some(&version))
                .map_err(map_update_err)?;
            let (sha256, _) = sha256_file_hex(&path)
                .map_err(|e| internal_err(&format!("Unable to hash staged installer: {e}")))?;
            ctx.log_event(
                "update",
                "info",
                "ShieldPlus installer verified",
                &format!("Verified SHA-256 of ShieldPlus installer v{version} ready to launch."),
            );
            Ok(ServiceReply::AppUpdateLaunch {
                installer_path: path.to_string_lossy().into_owned(),
                version: version.clone(),
                sha256,
                note: format!(
                    "Verified SHA-256 of ShieldPlus installer v{version}; ready to launch interactively."
                ),
            })
        }
        ServiceOperation::ImportOfflineBundle { bundle_path } => {
            let verifier =
                BundleVerifier::release_default().map_err(|e| internal_err(&e.to_string()))?;
            let gen_entry = ctx
                .updater
                .import_offline_bundle(&ctx.storage, &PathBuf::from(&bundle_path), None, &verifier)
                .map_err(map_update_err)?;
            ctx.log_event(
                "update",
                "info",
                "Signed offline update imported",
                &format!(
                    "Activated generation {} ({})",
                    gen_entry.id, gen_entry.version
                ),
            );
            let clam = ctx.discover_clamav();
            let overview = ctx
                .updater
                .overview(&ctx.storage, clam.as_ref())
                .map_err(map_update_err)?;
            Ok(ServiceReply::UpdateStatus(overview))
        }
        ServiceOperation::RollbackEngineGeneration { channel } => {
            let gen_entry = ctx
                .updater
                .rollback_channel(&ctx.storage, channel)
                .map_err(map_update_err)?;
            ctx.log_event(
                "update",
                "medium",
                "Update generation rolled back",
                &format!("Rolled back {:?} to {}", channel, gen_entry.id),
            );
            let clam = ctx.discover_clamav();
            let overview = ctx
                .updater
                .overview(&ctx.storage, clam.as_ref())
                .map_err(map_update_err)?;
            Ok(ServiceReply::UpdateStatus(overview))
        }
        ServiceOperation::GetDiagnostics => Ok(ServiceReply::Diagnostics(build_diagnostics(ctx))),
        _ => Err(internal_err("Unrouted scan operation")),
    }
}

fn toggle_scan_pause(
    ctx: &ServiceContext,
    job_id: &str,
    pause: bool,
) -> Result<ServiceReply, ApiError> {
    let mut guard = ctx
        .active_scans
        .lock()
        .map_err(|_| internal_err("Scan lock poisoned"))?;
    let Some(handle) = guard.iter_mut().find(|h| h.job_id == job_id) else {
        return Err(ApiError {
            code: ApiErrorCode::ScanNotRunning,
            message: format!("Scan '{job_id}' is not active."),
        });
    };
    handle.paused.store(pause, Ordering::Relaxed);
    handle.progress.status = if pause {
        ScanJobStatus::Paused
    } else {
        ScanJobStatus::Running
    };
    handle.progress.status_detail = Some(if pause {
        "Paused".to_owned()
    } else {
        "Resuming scan...".to_owned()
    });
    Ok(ServiceReply::Ack)
}

fn cancel_active_scan(ctx: &ServiceContext, job_id: &str) -> Result<ServiceReply, ApiError> {
    let mut guard = ctx
        .active_scans
        .lock()
        .map_err(|_| internal_err("Scan lock poisoned"))?;
    let Some(handle) = guard.iter_mut().find(|h| h.job_id == job_id) else {
        return Err(ApiError {
            code: ApiErrorCode::ScanNotRunning,
            message: format!("Scan '{job_id}' is not active."),
        });
    };
    handle.cancelled.store(true, Ordering::Relaxed);
    handle.paused.store(false, Ordering::Relaxed);
    handle.progress.status = ScanJobStatus::Cancelling;
    handle.progress.status_detail = Some("Cancelling...".to_owned());
    Ok(ServiceReply::Ack)
}

fn add_exclusion(
    ctx: &ServiceContext,
    caller: &CallerIdentity,
    kind: ExclusionKind,
    value: &str,
    reason: &str,
    expected_revision: u64,
) -> Result<ServiceReply, ApiError> {
    let trimmed = value.trim().to_owned();
    if trimmed.is_empty() || reason.trim().is_empty() {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Exclusion target and justification reason are required.".to_owned(),
        });
    }
    if kind == ExclusionKind::Sha256
        && (trimmed.len() != 64 || !trimmed.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "SHA-256 exclusion must be exactly 64 hexadecimal characters.".to_owned(),
        });
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let entry = ExclusionEntry {
        id: format!("exc-{}", Uuid::new_v4()),
        kind,
        value: trimmed,
        reason: reason.trim().to_owned(),
        actor: caller.sid.clone(),
        revision: expected_revision,
        created_at_unix_seconds: now,
    };
    ctx.storage
        .add_exclusion(&entry, expected_revision)
        .map_err(map_storage_err)?;
    ctx.log_event(
        "policy",
        "medium",
        "Scan exclusion added",
        &format!("Excluded {} ({})", entry.value, entry.reason),
    );
    let list = ctx.storage.list_exclusions().map_err(map_storage_err)?;
    Ok(ServiceReply::Exclusions(list))
}

fn build_diagnostics(ctx: &ServiceContext) -> DiagnosticsSnapshot {
    let status = ctx.runtime_status();
    let schema_version = ctx.storage.schema_version().unwrap_or(0);
    let recent_errors = ctx
        .recent_errors
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    let db_path = ctx.config.data_dir.join("shieldplus.db");
    DiagnosticsSnapshot {
        service_mode: ctx.config.mode.as_str().to_owned(),
        service_pid: Some(std::process::id()),
        pipe_name: ctx.config.pipe_name.clone(),
        database_path_redacted: redact_sensitive_paths(&db_path.to_string_lossy()),
        schema_version,
        clamav_version: status.clamav.version,
        clamav_db_version: status.clamav.signature_version,
        yara_generation: status.yara_x.version,
        recent_errors,
    }
}

fn map_quarantine_err(err: QuarantineError) -> ApiError {
    match err {
        QuarantineError::UnsafeTarget(msg) => ApiError {
            code: ApiErrorCode::InvalidInput,
            message: msg,
        },
        QuarantineError::NotFound(id) => ApiError {
            code: ApiErrorCode::InvalidInput,
            message: format!("Quarantine item '{id}' not found."),
        },
        QuarantineError::InvalidState { id } => ApiError {
            code: ApiErrorCode::InvalidState,
            message: format!("Quarantine item '{id}' cannot change from its current state."),
        },
        QuarantineError::RestoreConflict(path) => ApiError {
            code: ApiErrorCode::Conflict,
            message: format!("Restore destination already exists: {path}"),
        },
        QuarantineError::VaultCorrupted(msg) => ApiError {
            code: ApiErrorCode::Internal,
            message: format!("Vault checksum mismatch: {msg}"),
        },
        QuarantineError::Storage(e) => map_storage_err(e),
        QuarantineError::Io(e) => ApiError {
            code: ApiErrorCode::Internal,
            message: format!("Quarantine I/O error: {e}"),
        },
    }
}

fn map_update_err(err: UpdateError) -> ApiError {
    match err {
        UpdateError::Bundle(b) => ApiError {
            code: ApiErrorCode::InvalidInput,
            message: b.to_string(),
        },
        UpdateError::InvalidPayload(msg) => ApiError {
            code: ApiErrorCode::InvalidInput,
            message: msg,
        },
        UpdateError::EngineUnavailable(msg) => ApiError {
            code: ApiErrorCode::EngineUnavailable,
            message: msg,
        },
        UpdateError::FreshClamFailed(msg) => ApiError {
            code: ApiErrorCode::Internal,
            message: msg,
        },
        UpdateError::Storage(e) => map_storage_err(e),
        UpdateError::Io(e) => ApiError {
            code: ApiErrorCode::Internal,
            message: e.to_string(),
        },
    }
}

fn internal_err(msg: &str) -> ApiError {
    ApiError {
        code: ApiErrorCode::Internal,
        message: msg.to_owned(),
    }
}
