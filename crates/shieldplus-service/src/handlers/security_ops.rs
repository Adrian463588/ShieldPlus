use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};

use shieldplus_contracts::{
    ipc::{ServiceOperation, ServiceReply},
    protection::{AlertSeverity, BehavioralAlert, BehavioralAlertStatus, BehavioralCategory},
    scan::{ApiError, ApiErrorCode},
    security_intel::{
        AdvancedSecurityOverview, CanaryState, CanaryStatus, DeferredCapabilityNote,
        IntegrityBaselineEntry, IntegrityBaselineStatus, RepoAdoptionDecision, RepoAuditEntry,
    },
};
use shieldplus_scanner::bundles::sha256_file_hex;
use shieldplus_windows::{fs::is_reparse_point, inspect::inspect_pe_and_trust};
use uuid::Uuid;

use super::map_storage_err;
use crate::{
    monitors::{apply_monitoring_state, has_canary_markers, is_local_disk_path},
    state::{ServiceContext, now_unix_seconds},
};

/// Returns the verified audit ledger across all 10 analyzed GitHub reference repositories (`E12-F01`).
#[must_use]
pub fn static_repo_audits() -> Vec<RepoAuditEntry> {
    vec![
        RepoAuditEntry {
            repo: "blade391off/Blade-Antivirus".to_owned(),
            commit_sha: "51b457ca3c4afefd3dbbe58a384172047e18cb4a".to_owned(),
            license_spdx: "NOASSERTION".to_owned(),
            decision: RepoAdoptionDecision::Reuse,
            feature_ids: "E01-F01,E14-F03".to_owned(),
            notes: "Existing Rust/ClamAV/YARA-X pipeline retained; throughput benchmarked in Sprint 12."
                .to_owned(),
        },
        RepoAuditEntry {
            repo: "vulnix0x4/a-better-antivirus".to_owned(),
            commit_sha: "d0d5564d7212001fd12f8f99963ff7bb1d17a635".to_owned(),
            license_spdx: "MIT".to_owned(),
            decision: RepoAdoptionDecision::New,
            feature_ids: "E12-F03".to_owned(),
            notes: "Alert-only synthetic canary decoys implemented safely without process suspension or fake secrets."
                .to_owned(),
        },
        RepoAuditEntry {
            repo: "HydraDragonAntivirus/HydraDragonAntivirus".to_owned(),
            commit_sha: "21878820b27a2ff3663a9fadcdeabeb46a701cca".to_owned(),
            license_spdx: "GPL-2.0".to_owned(),
            decision: RepoAdoptionDecision::Defer,
            feature_ids: "E12-F04,E12-F05,E12-F06".to_owned(),
            notes: "Bounded PE/correlation implemented originally; Sigma/Suricata/ML/kernel drivers deferred."
                .to_owned(),
        },
        RepoAuditEntry {
            repo: "SIImole-ofc1/ST-SoftwareTool".to_owned(),
            commit_sha: "137406862f809bfc54955c7dda830680459877bb".to_owned(),
            license_spdx: "NONE".to_owned(),
            decision: RepoAdoptionDecision::New,
            feature_ids: "E13-F02,E13-F04".to_owned(),
            notes: "Win32 DXGI/RAM/Disk telemetry and hidden-file inspection written in original GPL-3.0 Rust; no code reused."
                .to_owned(),
        },
        RepoAuditEntry {
            repo: "boxaccount/webroot-secureanywhere-antivirus".to_owned(),
            commit_sha: "3b80c0f35ef79a0f3b8203b2a813559c64903fc4".to_owned(),
            license_spdx: "NONE".to_owned(),
            decision: RepoAdoptionDecision::Reject,
            feature_ids: "E12-F01".to_owned(),
            notes: "Static marketing HTML template only; rejected."
                .to_owned(),
        },
        RepoAuditEntry {
            repo: "Ahasun-h/SecurityGuard".to_owned(),
            commit_sha: "12e83b2233d8b90bd4d995acab62f655ae246d00".to_owned(),
            license_spdx: "MIT".to_owned(),
            decision: RepoAdoptionDecision::New,
            feature_ids: "E12-F02".to_owned(),
            notes: "User-authorized SHA-256 + Authenticode host integrity baseline persisted in SQLite v3."
                .to_owned(),
        },
        RepoAuditEntry {
            repo: "OCode3546/KillingTheRats".to_owned(),
            commit_sha: "74e1d5d54cc766fa26346caf701e1db33ecba71c".to_owned(),
            license_spdx: "GPL-2.0".to_owned(),
            decision: RepoAdoptionDecision::Reuse,
            feature_ids: "E01-F01,E04-F01".to_owned(),
            notes: "Existing Tauri/ClamAV desktop workflow preserved without Flutter rewrite."
                .to_owned(),
        },
        RepoAuditEntry {
            repo: "zain-hass/G-Data-Total-Security-Windows-Guide".to_owned(),
            commit_sha: "73228ae9ec3f9f895feabe74ea4f9325417f4770".to_owned(),
            license_spdx: "NONE".to_owned(),
            decision: RepoAdoptionDecision::ReferenceOnly,
            feature_ids: "E12-F01".to_owned(),
            notes: "Documentation-only reference."
                .to_owned(),
        },
        RepoAuditEntry {
            repo: "87owo/PYAS".to_owned(),
            commit_sha: "d2aec13e0ed0461d831fbd8992adf6bdb821b5bc".to_owned(),
            license_spdx: "NON-OSI".to_owned(),
            decision: RepoAdoptionDecision::Reject,
            feature_ids: "E12-F04,E12-F05,E12-F06".to_owned(),
            notes: "Non-OSI license; zero upstream code reused. Inspired original GPL-3.0 correlation and PE audit design only."
                .to_owned(),
        },
        RepoAuditEntry {
            repo: "linx-systems/clamui".to_owned(),
            commit_sha: "ba05cee46dfd4a309317441b88b894f20f89371a".to_owned(),
            license_spdx: "MIT".to_owned(),
            decision: RepoAdoptionDecision::Reuse,
            feature_ids: "E01-F01..E01-F06".to_owned(),
            notes: "Patterns already implemented natively in ShieldPlus ClamAV + FreshClam suite."
                .to_owned(),
        },
    ]
}

/// Lists explicitly deferred high-risk/out-of-scope reference capabilities (`E12-F06`).
#[must_use]
pub fn deferred_notes() -> Vec<DeferredCapabilityNote> {
    vec![
        DeferredCapabilityNote {
            capability: "Sigma & Suricata Network Rulesets".to_owned(),
            decision: "Deferred".to_owned(),
            reason: "Requires dedicated event-log collector / packet capture driver beyond lightweight AV footprint."
                .to_owned(),
        },
        DeferredCapabilityNote {
            capability: "Kernel Minifilter & Hypervisor Enforcement".to_owned(),
            decision: "Deferred".to_owned(),
            reason: "Requires EV Authenticode driver signing and Windows HLK certification (never ship test-signed drivers)."
                .to_owned(),
        },
        DeferredCapabilityNote {
            capability: "Heuristic ML PE Classifiers".to_owned(),
            decision: "Deferred".to_owned(),
            reason: "High false-positive risk without curated benign/malware PE corpus and independent lab calibration."
                .to_owned(),
        },
    ]
}

/// Dispatches Sprint 10 advanced security operations (`E12-F01`..`E12-F06`).
///
/// # Errors
/// Returns `ApiError` on invalid paths, reparse points, I/O errors, or SQL failures.
pub fn handle(ctx: &Arc<ServiceContext>, op: ServiceOperation) -> Result<ServiceReply, ApiError> {
    match op {
        ServiceOperation::GetAdvancedSecurityOverview => get_overview(ctx),
        ServiceOperation::ApproveIntegrityBaseline { path } => approve_baseline(ctx, &path),
        ServiceOperation::RemoveIntegrityBaseline { id } => {
            ctx.storage
                .remove_integrity_baseline(&id)
                .map_err(map_storage_err)?;
            let list = ctx
                .storage
                .list_integrity_baselines()
                .map_err(map_storage_err)?;
            Ok(ServiceReply::IntegrityBaselines(list))
        }
        ServiceOperation::CheckIntegrityBaselines => check_baselines(ctx),
        ServiceOperation::ConfigureCanaryDir { directory, enabled } => {
            configure_canary(ctx, directory.as_deref(), enabled)
        }
        ServiceOperation::InspectFileStatic { path } => inspect_file_static(&path),
        _ => Err(ApiError {
            code: ApiErrorCode::Internal,
            message: "Unrouted security operation".to_owned(),
        }),
    }
}

fn get_overview(ctx: &Arc<ServiceContext>) -> Result<ServiceReply, ApiError> {
    let baselines = ctx
        .storage
        .list_integrity_baselines()
        .map_err(map_storage_err)?;
    let mut canary = ctx.storage.get_canary_state().map_err(map_storage_err)?;
    if canary.enabled
        && canary.status == CanaryStatus::ArmedAlertOnly
        && !has_canary_markers(&canary)
    {
        canary.status = CanaryStatus::BlockedOrMissing;
    }
    let correlated_threats = ctx
        .storage
        .list_correlated_threats(50)
        .map_err(map_storage_err)?;
    Ok(ServiceReply::AdvancedSecurityOverview(Box::new(
        AdvancedSecurityOverview {
            baselines,
            canary,
            correlated_threats,
            deferred: deferred_notes(),
            repo_audits: static_repo_audits(),
        },
    )))
}

fn validate_regular_file(raw_path: &str) -> Result<PathBuf, ApiError> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "File path is required.".to_owned(),
        });
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() || !path.is_file() || is_reparse_point(&path) {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: format!("Target must be an accessible non-reparse file: {trimmed}"),
        });
    }
    Ok(path)
}

fn approve_baseline(ctx: &Arc<ServiceContext>, raw_path: &str) -> Result<ServiceReply, ApiError> {
    let path = validate_regular_file(raw_path)?;
    let (sha256, size_bytes) = sha256_file_hex(&path).map_err(|e| ApiError {
        code: ApiErrorCode::InvalidInput,
        message: format!("Failed hashing baseline target: {e}"),
    })?;
    let inspected = inspect_pe_and_trust(&path, sha256.clone());
    let now = now_unix_seconds();
    let entry = IntegrityBaselineEntry {
        id: format!("base-{}", Uuid::new_v4()),
        path: path.to_string_lossy().into_owned(),
        sha256,
        size_bytes,
        signature_status: inspected.signature_status,
        publisher: inspected.publisher,
        status: IntegrityBaselineStatus::Healthy,
        approved_at_unix_seconds: now,
        last_checked_unix_seconds: now,
    };
    ctx.storage
        .upsert_integrity_baseline(&entry)
        .map_err(map_storage_err)?;
    ctx.log_event(
        "integrity",
        "info",
        "Host integrity baseline approved",
        &format!("Recorded SHA-256 baseline for {}", entry.path),
    );
    let list = ctx
        .storage
        .list_integrity_baselines()
        .map_err(map_storage_err)?;
    Ok(ServiceReply::IntegrityBaselines(list))
}

fn check_baselines(ctx: &Arc<ServiceContext>) -> Result<ServiceReply, ApiError> {
    let entries = ctx
        .storage
        .list_integrity_baselines()
        .map_err(map_storage_err)?;
    let now = now_unix_seconds();

    for entry in &entries {
        let p = Path::new(&entry.path);
        if !p.is_file() || is_reparse_point(p) {
            ctx.storage
                .update_integrity_baseline_status(
                    &entry.id,
                    IntegrityBaselineStatus::Missing,
                    entry.signature_status,
                    now,
                )
                .map_err(map_storage_err)?;
            ctx.log_event(
                "integrity",
                "high",
                "Integrity baseline file missing",
                &format!(
                    "Monitored baseline target missing or replaced: {}",
                    entry.path
                ),
            );
            continue;
        }
        let Ok((sha256, _size)) = sha256_file_hex(p) else {
            ctx.storage
                .update_integrity_baseline_status(
                    &entry.id,
                    IntegrityBaselineStatus::Unknown,
                    entry.signature_status,
                    now,
                )
                .map_err(map_storage_err)?;
            continue;
        };
        let pe = inspect_pe_and_trust(p, sha256.clone());
        let status = if !sha256.eq_ignore_ascii_case(&entry.sha256) {
            IntegrityBaselineStatus::ModifiedHash
        } else if pe.signature_status != entry.signature_status {
            IntegrityBaselineStatus::SignatureChanged
        } else {
            IntegrityBaselineStatus::Healthy
        };
        ctx.storage
            .update_integrity_baseline_status(&entry.id, status, pe.signature_status, now)
            .map_err(map_storage_err)?;

        if matches!(
            status,
            IntegrityBaselineStatus::ModifiedHash | IntegrityBaselineStatus::SignatureChanged
        ) {
            let detail = format!("Host integrity drift ({status:?}) on {}", entry.path);
            let _ = ctx.storage.record_correlated_finding(
                &entry.path,
                Some(&sha256),
                "integrityBaseline",
                "HostIntegrityDrift",
                "high",
                now,
            );
            let _ = ctx.storage.record_behavioral_alert(&BehavioralAlert {
                id: format!("alert-{}", Uuid::new_v4()),
                category: BehavioralCategory::PersistenceChange,
                severity: AlertSeverity::High,
                confidence_percent: 90,
                process_name: "Host Integrity Check".to_owned(),
                process_id: None,
                target_path: Some(entry.path.clone()),
                evidence: detail.clone(),
                heuristic_note:
                    "Detected post-approval SHA-256 or Authenticode change against stored baseline."
                        .to_owned(),
                created_at_unix_seconds: now,
                status: BehavioralAlertStatus::Open,
            });
            ctx.push_notification("high", "Integrity baseline changed", &detail, "/protection");
            ctx.log_event("integrity", "high", "Integrity drift detected", &detail);
        }
    }

    let updated = ctx
        .storage
        .list_integrity_baselines()
        .map_err(map_storage_err)?;
    Ok(ServiceReply::IntegrityBaselines(updated))
}

fn configure_canary(
    ctx: &Arc<ServiceContext>,
    directory: Option<&str>,
    enabled: bool,
) -> Result<ServiceReply, ApiError> {
    let prev = ctx.storage.get_canary_state().map_err(map_storage_err)?;
    if !enabled {
        let next = CanaryState {
            enabled: false,
            directory: None,
            canary_files: Vec::new(),
            status: CanaryStatus::Inactive,
            last_event_unix_seconds: prev.last_event_unix_seconds,
            last_event_detail: prev.last_event_detail,
        };
        ctx.storage
            .save_canary_state(&next)
            .map_err(map_storage_err)?;
        refresh_canary_watch(ctx);
        ctx.log_event(
            "canary",
            "info",
            "Synthetic canary decoys disarmed",
            "Canary alerts are off. Marker files were left in place.",
        );
        return get_overview(ctx);
    }

    let raw_dir = directory
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Choose a writable user folder for synthetic canary decoys.".to_owned(),
        })?;
    let dir_path = PathBuf::from(raw_dir);
    let invalid_folder = || ApiError {
        code: ApiErrorCode::InvalidInput,
        message: "Choose an accessible local folder outside Windows and ShieldPlus data."
            .to_owned(),
    };
    if !is_local_disk_path(&dir_path)
        || !dir_path.is_dir()
        || dir_path.ancestors().any(is_reparse_point)
    {
        return Err(invalid_folder());
    }
    let canonical = fs::canonicalize(&dir_path).map_err(|_| invalid_folder())?;
    let restricted = ["WINDIR", "ProgramFiles", "ProgramFiles(x86)", "ProgramData"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .chain([ctx.config.data_dir.clone()]);
    if !is_local_disk_path(&canonical)
        || restricted
            .filter_map(|p| fs::canonicalize(p).ok())
            .any(|restricted_root| {
                canonical.ancestors().any(|ancestor| {
                    ancestor
                        .to_string_lossy()
                        .eq_ignore_ascii_case(&restricted_root.to_string_lossy())
                })
            })
    {
        return Err(invalid_folder());
    }

    if fs::canonicalize(&canonical).map_err(|_| invalid_folder())? != canonical
        || canonical.ancestors().any(is_reparse_point)
    {
        return Err(invalid_folder());
    }
    let dir_path = canonical;
    let target = dir_path.join(format!(".shieldplus_canary_{}.txt", Uuid::new_v4()));
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&target)
        .and_then(|mut file| {
            file.write_all(b"ShieldPlus canary marker. This file contains no personal data.\n")
        })
        .map_err(|e| ApiError {
            code: ApiErrorCode::InvalidInput,
            message: format!("Could not create a marker in the selected folder: {e}"),
        })?;

    let state = CanaryState {
        enabled: true,
        directory: Some(dir_path.to_string_lossy().into_owned()),
        canary_files: vec![target.to_string_lossy().into_owned()],
        status: CanaryStatus::ArmedAlertOnly,
        last_event_unix_seconds: prev.last_event_unix_seconds,
        last_event_detail: prev.last_event_detail,
    };
    ctx.storage
        .save_canary_state(&state)
        .map_err(map_storage_err)?;
    refresh_canary_watch(ctx);
    ctx.log_event(
        "canary",
        "info",
        "Synthetic canary decoys armed",
        &format!(
            "Alert-only synthetic decoys active in {}",
            dir_path.display()
        ),
    );
    get_overview(ctx)
}

fn refresh_canary_watch(ctx: &Arc<ServiceContext>) {
    if let Ok(settings) = ctx.storage.get_settings()
        && settings.monitoring_enabled
    {
        let current = ctx.monitor.lock().map_or_else(
            |_| Vec::new(),
            |monitor| monitor.watched_paths.iter().map(PathBuf::from).collect(),
        );
        apply_monitoring_state(ctx, true, current);
    }
}

fn inspect_file_static(raw_path: &str) -> Result<ServiceReply, ApiError> {
    let path = validate_regular_file(raw_path)?;
    let (sha256, _size) = sha256_file_hex(&path).map_err(|e| ApiError {
        code: ApiErrorCode::InvalidInput,
        message: format!("Failed hashing target for inspection: {e}"),
    })?;
    Ok(ServiceReply::StaticPeInspection(inspect_pe_and_trust(
        &path, sha256,
    )))
}
