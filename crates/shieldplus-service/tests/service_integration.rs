#![cfg(windows)]

use std::{
    cmp::Ordering,
    fs,
    path::PathBuf,
    thread,
    time::{Duration, Instant, SystemTime},
};

use shieldplus_contracts::{
    ipc::{ServiceOperation, ServiceReply, SettingsPatch},
    network::{DnsAction, FirewallAction, FirewallDirection, FirewallProfile, FirewallRuleDraft},
    privacy::ParentalFilterPolicy,
    protection::{MissedRunPolicy, ResourceProfile, ScanSchedule, ScheduleCadence, UsbPolicy},
    scan::{
        ApiErrorCode, RestoreConflictPolicy, ScanJobStatus, ScanMode, ScanRequest, ScanVerdict,
    },
};
use shieldplus_service::{
    auth::authorize_operation,
    config::{ServiceConfig, ServiceRuntimeMode},
    handlers::network_privacy_ops::compare_versions,
    monitors::{apply_monitoring_state, evaluate_due_schedules},
    server::{ServiceHost, call_pipe_operation},
};
use shieldplus_windows::pipe::CallerIdentity;
use tempfile::TempDir;
use uuid::Uuid;

fn test_config(dir: &TempDir) -> ServiceConfig {
    let res = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .parent()
        .expect("root")
        .join("resources");
    let ext = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .parent()
        .expect("root")
        .join("extensions")
        .join("shieldplus-browser");
    let pipe = format!(r"\\.\pipe\ShieldPlusTest-{}", Uuid::new_v4());
    let mut cfg = ServiceConfig::from_args(&[
        "--pipe-name".to_owned(),
        pipe,
        "--data-dir".to_owned(),
        dir.path().to_string_lossy().into_owned(),
    ]);
    cfg.resource_dir = Some(res);
    cfg.extension_dir = Some(ext);
    cfg
}

#[test]
fn cleanup_is_restricted_to_the_local_session_owner() {
    let owner = CallerIdentity {
        pid: 1,
        sid: "S-1-5-21-1000".to_owned(),
        is_admin: false,
        is_same_user: true,
    };
    assert!(
        authorize_operation(
            &ServiceOperation::PreviewCleanup,
            &owner,
            &owner.sid,
            ServiceRuntimeMode::LocalSession
        )
        .is_ok()
    );
    assert!(
        authorize_operation(
            &ServiceOperation::PreviewCleanup,
            &owner,
            "S-1-5-19",
            ServiceRuntimeMode::LocalSession
        )
        .is_err()
    );
    assert!(
        authorize_operation(
            &ServiceOperation::PreviewCleanup,
            &owner,
            &owner.sid,
            ServiceRuntimeMode::ScmService
        )
        .is_err()
    );
}

#[test]
fn cleanup_preview_authorizes_only_unchanged_files_and_cannot_be_replayed() {
    let dir = TempDir::new().expect("isolated work directory");
    let profile = fs::canonicalize(dir.path()).unwrap().join("profile");
    let temp = profile.join("Temp");
    fs::create_dir_all(&temp).unwrap();
    let reviewed = temp.join("approved.txt");
    let changed = temp.join("changed.txt");
    for path in [&reviewed, &changed] {
        fs::write(path, b"old").unwrap();
        fs::OpenOptions::new()
            .write(true)
            .open(path)
            .unwrap()
            .set_times(
                fs::FileTimes::new().set_modified(SystemTime::now() - Duration::from_secs(3600)),
            )
            .unwrap();
        for _ in 0..20 {
            if shieldplus_windows::fs::cleanup_file_identity(path).is_ok() {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
        let identity = shieldplus_windows::fs::cleanup_file_identity(path)
            .expect("fixture must resolve to an exclusive cleanup handle");
        assert_eq!(identity.size_bytes, 3);
    }

    let mut cfg = test_config(&dir);
    cfg.mode = ServiceRuntimeMode::LocalSession;
    cfg.data_dir = dir.path().join("service");
    cfg.local_app_data = Some(profile);
    let pipe = cfg.pipe_name.clone();
    let _host = ServiceHost::start(cfg).expect("start isolated service");
    let send = |operation| call_pipe_operation(&pipe, Duration::from_secs(3), operation);
    let ServiceReply::CleanupPreview(preview) =
        send(ServiceOperation::PreviewCleanup).expect("cleanup preview")
    else {
        panic!("Expected cleanup preview");
    };
    assert_eq!(preview.total_bytes, 6);
    assert_eq!(preview.candidates.len(), 1);
    fs::write(&changed, b"changed benign file").unwrap();
    let execute = || ServiceOperation::ExecuteCleanup {
        preview_id: preview.preview_id.clone(),
        candidate_ids: vec![preview.candidates[0].id.clone()],
    };
    let ServiceReply::CleanupOutcome(outcome) = send(execute()).expect("cleanup outcome") else {
        panic!("Expected cleanup outcome");
    };
    assert_eq!(
        (
            outcome.deleted_files,
            outcome.freed_bytes,
            outcome.skipped_files
        ),
        (1, 3, 1)
    );
    assert!(!reviewed.exists());
    assert_eq!(fs::read(changed).unwrap(), b"changed benign file");
    assert_eq!(send(execute()).unwrap_err().code, ApiErrorCode::Conflict);
}

#[test]
fn pipe_scan_quarantine_and_export_work_end_to_end() {
    let data_dir = TempDir::new().expect("data dir");
    let target_dir = TempDir::new().expect("target dir");
    let cfg = test_config(&data_dir);
    let pipe = cfg.pipe_name.clone();
    let mut host = ServiceHost::start(cfg).expect("start service");

    let marker_file = target_dir.path().join("test-marker.txt");
    let marker = concat!(
        "SHIELDPLUS-SAFE-VERIFICATION-MARKER\n",
        "SIMULATED-DETECTION-TEST-ONLY\n"
    );
    fs::write(&marker_file, marker).expect("write marker");

    let ServiceReply::RuntimeStatus(status) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::GetRuntimeStatus,
    )
    .expect("runtime status") else {
        panic!("expected RuntimeStatus");
    };
    assert_eq!(status.yara_x.version.as_deref(), Some("yaraRules-1"));

    let ServiceReply::MaybeScanProgress(Some(started)) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::StartScan {
            request: ScanRequest {
                mode: ScanMode::Custom,
                targets: vec![target_dir.path().to_string_lossy().into_owned()],
                use_smart_cache: false,
            },
        },
    )
    .expect("start scan") else {
        panic!("expected MaybeScanProgress");
    };

    for _ in 0..240 {
        let ServiceReply::MaybeScanProgress(active) = call_pipe_operation(
            &pipe,
            Duration::from_secs(2),
            ServiceOperation::GetActiveScan,
        )
        .expect("active scan") else {
            panic!("expected progress");
        };
        if active.is_none() {
            break;
        }
        thread::sleep(Duration::from_millis(250));
    }

    let ServiceReply::MaybeScanReport(Some(report)) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::GetScanReport {
            job_id: started.job_id.clone(),
        },
    )
    .expect("get report") else {
        panic!("expected report");
    };
    assert_eq!(report.verdict, ScanVerdict::Detected);
    assert_ne!(report.findings.len(), 0);
    assert_ne!(report.status, ScanJobStatus::Queued);

    let ServiceReply::QuarantineItem(qitem) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::QuarantineFile {
            path: marker_file.to_string_lossy().into_owned(),
            signature: "TestRule".to_owned(),
        },
    )
    .expect("quarantine") else {
        panic!("expected QuarantineItem");
    };
    assert!(!marker_file.exists());

    // Delete without confirmation must be rejected cleanly
    let del_err = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::DeleteQuarantine {
            id: qitem.id.clone(),
            confirmed: false,
        },
    )
    .expect_err("unconfirmed delete refused");
    assert_eq!(del_err.code, ApiErrorCode::InvalidInput);

    let ServiceReply::QuarantineItem(restored) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::RestoreQuarantine {
            id: qitem.id,
            conflict_policy: RestoreConflictPolicy::RenameWithSuffix,
        },
    )
    .expect("restore") else {
        panic!("expected restored item");
    };
    assert!(PathBuf::from(&restored.original_path).is_file());
    host.shutdown();
}

#[test]
fn non_admin_authorization_blocks_privileged_actions_and_versions_match() {
    let non_admin = CallerIdentity {
        pid: 1234,
        sid: "S-1-5-21-1000".to_owned(),
        is_admin: false,
        is_same_user: true,
    };
    let fw_err = authorize_operation(
        &ServiceOperation::ApplyFirewallRule {
            draft: FirewallRuleDraft {
                id: None,
                name: "BlockTest".to_owned(),
                application_path: "*".to_owned(),
                direction: FirewallDirection::Outbound,
                action: FirewallAction::Block,
                profile: FirewallProfile::All,
                protocol: "ANY".to_owned(),
                port: None,
                enabled: true,
                expected_revision: None,
            },
        },
        &non_admin,
        "S-1-5-21-1000",
        ServiceRuntimeMode::LocalSession,
    )
    .expect_err("non-admin firewall apply rejected");
    assert_eq!(fw_err.code, ApiErrorCode::Unauthorized);

    let hosts_err = authorize_operation(
        &ServiceOperation::SetDnsProtection {
            enabled: true,
            apply_hosts_sinkhole: true,
        },
        &non_admin,
        "S-1-5-21-1000",
        ServiceRuntimeMode::LocalSession,
    )
    .expect_err("non-admin hosts sinkhole rejected");
    assert_eq!(hosts_err.code, ApiErrorCode::Unauthorized);

    assert_eq!(compare_versions("24.08", "24.9"), Some(Ordering::Less));
    assert_eq!(
        compare_versions("131.0.6778.86", "131.0.6778.86"),
        Some(Ordering::Equal)
    );
}

#[test]
fn monitoring_burst_schedules_privacy_utilities_and_settings_work_via_pipe() {
    let data_dir = TempDir::new().expect("data dir");
    let watch_dir = TempDir::new().expect("watch dir");
    let cfg = test_config(&data_dir);
    let pipe = cfg.pipe_name.clone();
    let mut host = ServiceHost::start(cfg).expect("start service");

    // Enable ransomware burst monitoring + watcher on temporary folder
    let ServiceReply::Settings(s1) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::UpdateSettings {
            patch: SettingsPatch {
                ransomware_monitoring_enabled: Some(true),
                usb_policy: Some(UsbPolicy::Manual),
                resource_profile: Some(ResourceProfile::Balanced),
                ..SettingsPatch::default()
            },
            expected_revision: 1,
        },
    )
    .expect("update settings") else {
        panic!("expected settings");
    };
    assert_eq!(s1.revision, 2);

    let read_protection = || {
        let ServiceReply::ProtectionOverview(overview) = call_pipe_operation(
            &pipe,
            Duration::from_secs(3),
            ServiceOperation::GetProtectionOverview,
        )
        .expect("protection overview") else {
            panic!("expected ProtectionOverview");
        };
        overview
    };
    apply_monitoring_state(&host.ctx, true, vec![watch_dir.path().to_path_buf()]);
    let readiness_probe = watch_dir.path().join("watcher-ready.txt");
    let readiness_deadline = Instant::now() + Duration::from_secs(10);
    while read_protection().monitoring.processed_events == 0 {
        assert!(
            Instant::now() < readiness_deadline,
            "Windows watcher did not process the readiness probe"
        );
        fs::write(&readiness_probe, "watcher readiness fixture").expect("write readiness probe");
        thread::sleep(Duration::from_millis(100));
    }

    // Create 18 distinct rapid modifications to trigger user-mode burst heuristic
    for i in 0..18 {
        let p = watch_dir.path().join(format!("doc-{i}.locked"));
        fs::write(&p, format!("burst-{i}")).expect("write burst");
    }
    let alert_deadline = Instant::now() + Duration::from_secs(10);
    while read_protection().behavioral_alerts.is_empty() {
        assert!(
            Instant::now() < alert_deadline,
            "Windows file burst did not produce a behavioral alert"
        );
        thread::sleep(Duration::from_millis(100));
    }

    let sched = ScanSchedule {
        id: "sched-due".to_owned(),
        name: "Nightly".to_owned(),
        mode: ScanMode::Custom,
        targets: vec![watch_dir.path().to_string_lossy().into_owned()],
        cadence: ScheduleCadence::Daily,
        hour_utc: 2,
        minute_utc: 0,
        weekday: None,
        interval_hours: None,
        timezone: "UTC".to_owned(),
        missed_run_policy: MissedRunPolicy::SkipUntilNext,
        next_run_unix_seconds: 1_000,
        last_run_unix_seconds: None,
        enabled: true,
    };
    call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::SaveSchedule { schedule: sched },
    )
    .expect("save schedule");
    evaluate_due_schedules(&host.ctx, 2_500);
    evaluate_due_schedules(&host.ctx, 2_500);
    host.shutdown();
}

#[test]
fn network_privacy_and_shredder_work_via_pipe() {
    let data_dir = TempDir::new().expect("data dir");
    let work_dir = TempDir::new().expect("work dir");
    let cfg = test_config(&data_dir);
    let pipe = cfg.pipe_name.clone();
    let mut host = ServiceHost::start(cfg).expect("start service");

    call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::AddDnsRule {
            domain: "tracker-test.invalid".to_owned(),
            action: DnsAction::Block,
            category: "tracker".to_owned(),
        },
    )
    .expect("add dns rule");

    let ServiceReply::ParentalPolicy(parental) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::SetParentalPolicy {
            policy: ParentalFilterPolicy {
                enabled: true,
                blocked_categories: vec!["gambling".to_owned()],
                custom_blocked_domains: vec![],
                allowed_exceptions: vec![],
                revision: 1,
                scope_note: String::new(),
            },
        },
    )
    .expect("save parental policy") else {
        panic!("expected parental");
    };
    assert_eq!(parental.revision, 2);

    let ServiceReply::PrivacyOverview(priv_ov) = call_pipe_operation(
        &pipe,
        Duration::from_secs(5),
        ServiceOperation::GetPrivacyOverview,
    )
    .expect("privacy overview") else {
        panic!("expected privacy overview");
    };
    assert_ne!(priv_ov.mitigations.len(), 0);

    let shred_target = work_dir.path().join("dispose.txt");
    fs::write(&shred_target, b"temporary sensitive bytes").expect("write shred target");
    let ServiceReply::ShredPreview(prev) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::PreviewShred {
            paths: vec![shred_target.to_string_lossy().into_owned()],
        },
    )
    .expect("preview shred") else {
        panic!("expected shred preview");
    };
    let ServiceReply::ShredOutcome(out) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::ExecuteShred {
            preview_id: prev.preview_id,
            confirmed: true,
        },
    )
    .expect("execute shred") else {
        panic!("expected shred outcome");
    };
    assert_eq!(out.shredded_files, 1);
    assert!(!shred_target.exists());

    host.shutdown();
}

#[test]
fn canary_keeps_existing_files_and_latches_a_single_windows_change_alert() {
    use shieldplus_contracts::security_intel::CanaryStatus;
    use shieldplus_service::monitors::apply_monitoring_state;

    let data = TempDir::new().expect("service data");
    let watched = TempDir::new().expect("ordinary watch root");
    let markers = TempDir::new().expect("marker directory");
    let existing = markers.path().join(".shieldplus_canary_readme.txt");
    fs::write(&existing, b"user file").expect("existing file fixture");
    let config = test_config(&data);
    let pipe = config.pipe_name.clone();
    let mut host = ServiceHost::start(config).expect("start isolated Windows service");
    let send = |op| call_pipe_operation(&pipe, Duration::from_secs(3), op).expect("request");
    let settings = host
        .ctx
        .storage
        .get_settings()
        .expect("read monitoring policy");
    host.ctx
        .storage
        .update_settings(
            &SettingsPatch {
                monitoring_enabled: Some(true),
                ..SettingsPatch::default()
            },
            settings.revision,
        )
        .expect("enable monitoring for disposable fixtures");
    apply_monitoring_state(&host.ctx, true, vec![watched.path().to_path_buf()]);
    let ServiceReply::AdvancedSecurityOverview(armed) =
        send(ServiceOperation::ConfigureCanaryDir {
            directory: Some(markers.path().to_string_lossy().into_owned()),
            enabled: true,
        })
    else {
        panic!("expected canary overview");
    };
    assert_eq!(
        fs::read(&existing).expect("existing file preserved"),
        b"user file"
    );
    assert_eq!(armed.canary.status, CanaryStatus::ArmedAlertOnly);
    assert_eq!(armed.canary.canary_files.len(), 1);
    let marker = std::path::PathBuf::from(&armed.canary.canary_files[0]);
    wait_for_canary_change(&host.ctx.storage, &marker);
    fs::write(&marker, b"another benign change").expect("repeat marker change");
    std::thread::sleep(Duration::from_millis(250));
    let evidence = host
        .ctx
        .storage
        .list_correlated_threats(10)
        .expect("correlations");
    assert_eq!(evidence.len(), 1);
    assert_eq!(evidence[0].hit_count, 1);
    assert!(evidence[0].summary.contains("changed"));
    let ServiceReply::ProtectionOverview(protection) =
        send(ServiceOperation::GetProtectionOverview)
    else {
        panic!("expected protection overview");
    };
    assert!(
        protection
            .monitoring
            .watched_paths
            .contains(&watched.path().to_string_lossy().into_owned())
    );

    let ServiceReply::AdvancedSecurityOverview(disarmed) =
        send(ServiceOperation::ConfigureCanaryDir {
            directory: None,
            enabled: false,
        })
    else {
        panic!("expected canary overview");
    };
    assert_eq!(disarmed.canary.status, CanaryStatus::Inactive);
    assert_eq!(
        fs::read(&marker).expect("modified marker retained"),
        b"another benign change"
    );
    fs::write(&marker, b"change after disarm").expect("inactive marker");
    std::thread::sleep(Duration::from_millis(200));
    let persisted = host.ctx.storage.get_canary_state().expect("canary state");
    assert_eq!(persisted.status, CanaryStatus::Inactive);
    assert!(persisted.last_event_unix_seconds.is_some());
    assert_eq!(
        host.ctx
            .storage
            .list_correlated_threats(10)
            .expect("correlations")[0]
            .hit_count,
        1
    );
    host.shutdown();
}

fn wait_for_canary_change(storage: &shieldplus_storage::Storage, marker: &std::path::Path) {
    use shieldplus_contracts::security_intel::CanaryStatus;

    let deadline = std::time::Instant::now() + Duration::from_secs(4);
    loop {
        fs::write(marker, b"benign QA modification").expect("modify synthetic marker");
        std::thread::sleep(Duration::from_millis(100));
        if storage.get_canary_state().expect("canary state").status == CanaryStatus::TriggeredAlert
        {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "Windows marker change was not observed"
        );
    }
}

#[test]
fn canary_status_reports_missing_after_monitoring_is_disabled() {
    use shieldplus_contracts::security_intel::CanaryStatus;
    use shieldplus_service::monitors::apply_monitoring_state;

    let data = TempDir::new().expect("service data");
    let monitored = TempDir::new().expect("monitoring folder");
    let markers = TempDir::new().expect("marker directory");
    let config = test_config(&data);
    let pipe = config.pipe_name.clone();
    let mut host = ServiceHost::start(config).expect("start isolated Windows service");
    let send = |op| call_pipe_operation(&pipe, Duration::from_secs(3), op).expect("request");
    let arm = || ServiceOperation::ConfigureCanaryDir {
        directory: Some(markers.path().to_string_lossy().into_owned()),
        enabled: true,
    };
    let ServiceReply::AdvancedSecurityOverview(armed) = send(arm()) else {
        panic!("expected canary overview");
    };
    apply_monitoring_state(&host.ctx, true, vec![monitored.path().to_path_buf()]);
    wait_for_canary_change(
        &host.ctx.storage,
        std::path::Path::new(&armed.canary.canary_files[0]),
    );
    let persisted = host.ctx.storage.get_canary_state().expect("previous alert");
    let ServiceReply::Settings(settings) = send(ServiceOperation::GetSettings) else {
        panic!("expected settings");
    };
    send(ServiceOperation::UpdateSettings {
        patch: SettingsPatch {
            monitoring_enabled: Some(false),
            ..SettingsPatch::default()
        },
        expected_revision: settings.revision,
    });
    let ServiceReply::ProtectionOverview(stopped) = send(ServiceOperation::GetProtectionOverview)
    else {
        panic!("expected protection overview");
    };
    assert!(!stopped.monitoring.active);
    let ServiceReply::AdvancedSecurityOverview(rearmed) = send(arm()) else {
        panic!("expected canary overview");
    };
    let new_marker = &rearmed.canary.canary_files[0];
    fs::remove_file(new_marker).expect("remove the new disposable marker");
    let ServiceReply::AdvancedSecurityOverview(missing) =
        send(ServiceOperation::GetAdvancedSecurityOverview)
    else {
        panic!("expected canary overview");
    };
    assert_eq!(missing.canary.status, CanaryStatus::BlockedOrMissing);
    assert_eq!(
        missing.canary.last_event_detail,
        persisted.last_event_detail
    );
    host.shutdown();
}

#[test]
fn sprint10_and_11_security_and_maintenance_ops_work_via_pipe() {
    use shieldplus_contracts::{
        security_intel::{CanaryStatus, IntegrityBaselineStatus, SignatureTrustStatus},
        utilities::CleanupOptions,
    };

    let data_dir = TempDir::new().expect("data dir");
    let work_dir = TempDir::new().expect("work dir");
    let canary_dir = work_dir.path().join("canary_fixture");
    fs::create_dir_all(&canary_dir).expect("create canary fixture");
    let sample_bin = work_dir.path().join("sample_tool.txt");
    fs::write(&sample_bin, b"baseline-v1").expect("write fixture");

    let cfg = test_config(&data_dir);
    let pipe = cfg.pipe_name.clone();
    let mut host = ServiceHost::start(cfg).expect("start service");

    let ServiceReply::IntegrityBaselines(bases) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::ApproveIntegrityBaseline {
            path: sample_bin.to_string_lossy().into_owned(),
        },
    )
    .expect("approve baseline") else {
        panic!("expected IntegrityBaselines");
    };
    assert_eq!(bases.len(), 1);
    assert_eq!(bases[0].status, IntegrityBaselineStatus::Healthy);

    // Tamper fixture -> integrity check must detect hash modification cleanly.
    fs::write(&sample_bin, b"tampered-v2").expect("tamper fixture");
    let ServiceReply::IntegrityBaselines(checked) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::CheckIntegrityBaselines,
    )
    .expect("check baselines") else {
        panic!("expected checked baselines");
    };
    assert_eq!(checked[0].status, IntegrityBaselineStatus::ModifiedHash);

    let ServiceReply::StaticPeInspection(pe) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::InspectFileStatic {
            path: r"C:\Windows\System32\notepad.exe".to_owned(),
        },
    )
    .expect("inspect notepad") else {
        panic!("expected StaticPeInspection");
    };
    assert!(pe.is_pe);
    assert_eq!(pe.signature_status, SignatureTrustStatus::Verified);

    let ServiceReply::AdvancedSecurityOverview(sec) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::ConfigureCanaryDir {
            directory: Some(canary_dir.to_string_lossy().into_owned()),
            enabled: true,
        },
    )
    .expect("arm canary") else {
        panic!("expected AdvancedSecurityOverview");
    };
    assert_eq!(sec.canary.status, CanaryStatus::ArmedAlertOnly);
    assert_eq!(sec.repo_audits.len(), 10);

    // Unconfirmed EmptyRecycleBin must be rejected by auth guard.
    let err = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::EmptyRecycleBin { confirmed: false },
    )
    .expect_err("unconfirmed empty recycle bin must fail");
    assert_eq!(err.code, ApiErrorCode::InvalidInput);

    let ServiceReply::CleanupPreview(preview) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::PreviewCleanupWithOptions {
            options: CleanupOptions {
                include_recycle_bin: true,
                include_browser_cache: false,
            },
        },
    )
    .expect("preview cleanup with options") else {
        panic!("expected CleanupPreview");
    };
    assert!(preview.recycle_bin.is_some());

    let ServiceReply::HardwareMetrics(hw) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::GetHardwareMetrics,
    )
    .expect("hardware metrics") else {
        panic!("expected HardwareMetrics");
    };
    assert!(hw.memory_total_bytes > 0);

    let ServiceReply::SoftwareInventory(sw) = call_pipe_operation(
        &pipe,
        Duration::from_secs(5),
        ServiceOperation::ListInstalledSoftware,
    )
    .expect("installed software") else {
        panic!("expected SoftwareInventory");
    };
    assert_ne!(sw.len(), 0);

    host.shutdown();
}

#[test]
fn sprint13_concurrent_multi_scan_auto_quarantine_drives_and_updates_work() {
    let data_dir = TempDir::new().expect("data dir");
    let work_dir = TempDir::new().expect("work dir");
    let (dir_a, dir_b) = setup_sprint13_scan_fixtures(&work_dir);

    let cfg = test_config(&data_dir);
    let pipe = cfg.pipe_name.clone();
    let mut host = ServiceHost::start(cfg).expect("start service");

    // 1. ListScanDrives returns host drives
    let ServiceReply::ScanDrives(drives) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::ListScanDrives,
    )
    .expect("list scan drives") else {
        panic!("expected ScanDrives");
    };
    assert_ne!(drives.len(), 0);

    // 2. Enable auto_quarantine so ScanReport records quarantined_files accurately
    let ServiceReply::Settings(cur_settings) =
        call_pipe_operation(&pipe, Duration::from_secs(3), ServiceOperation::GetSettings)
            .expect("get settings")
    else {
        panic!("expected Settings");
    };
    let _ = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::UpdateSettings {
            patch: SettingsPatch {
                auto_quarantine: Some(true),
                ..SettingsPatch::default()
            },
            expected_revision: cur_settings.revision,
        },
    )
    .expect("enable auto quarantine");

    // 3. Unconfirmed InstallAppUpdate must be rejected
    let unconfirmed_err = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::InstallAppUpdate {
            version: "0.1.0-alpha.99".to_owned(),
            confirmed: false,
        },
    )
    .expect_err("unconfirmed app update install must fail");
    assert_eq!(unconfirmed_err.code, ApiErrorCode::InvalidInput);

    // 4. Launch two distinct concurrent scans back-to-back
    let ServiceReply::MaybeScanProgress(Some(job_a)) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::StartScan {
            request: ScanRequest {
                mode: ScanMode::Custom,
                targets: vec![dir_a.to_string_lossy().into_owned()],
                use_smart_cache: false,
            },
        },
    )
    .expect("start scan A") else {
        panic!("expected job A progress");
    };

    let ServiceReply::MaybeScanProgress(Some(job_b)) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::StartScan {
            request: ScanRequest {
                mode: ScanMode::Custom,
                targets: vec![dir_b.to_string_lossy().into_owned()],
                use_smart_cache: false,
            },
        },
    )
    .expect("start scan B") else {
        panic!("expected job B progress");
    };
    assert_ne!(job_a.job_id, job_b.job_id);

    // Verify both concurrent jobs appear or complete cleanly across GetActiveScans + GetScanReport
    let ServiceReply::ActiveScans(_) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::GetActiveScans,
    )
    .expect("get active scans") else {
        panic!("expected ActiveScans");
    };

    // Wait for both jobs to persist into GetScanReport (allows real ClamAV DB load on hosts with ClamAV installed)
    let report_a = wait_for_scan_report(&pipe, &job_a.job_id);
    let report_b = wait_for_scan_report(&pipe, &job_b.job_id);
    assert_eq!(report_a.detected_files, 1);
    assert_eq!(report_a.quarantined_files, 1);
    assert_eq!(report_a.failed_quarantines, 0);
    assert_eq!(report_b.detected_files, 0);
    assert_ne!(report_b.scanned_files, 0);

    host.shutdown();
}

fn setup_sprint13_scan_fixtures(work_dir: &TempDir) -> (PathBuf, PathBuf) {
    let dir_a = work_dir.path().join("scan_a");
    let dir_b = work_dir.path().join("scan_b");
    fs::create_dir_all(&dir_a).expect("mkdir a");
    fs::create_dir_all(&dir_b).expect("mkdir b");
    fs::write(
        dir_a.join("safe-marker.txt"),
        concat!(
            "SHIELDPLUS-SAFE-VERIFICATION-MARKER\n",
            "SIMULATED-DETECTION-TEST-ONLY\n"
        ),
    )
    .expect("write marker");
    for i in 0..16 {
        fs::write(
            dir_b.join(format!("clean_{i:02}.txt")),
            format!("clean file {i}"),
        )
        .expect("write clean b");
    }
    (dir_a, dir_b)
}

fn wait_for_scan_report(pipe: &str, job_id: &str) -> shieldplus_contracts::scan::ScanReport {
    for _ in 0..240 {
        if let Ok(ServiceReply::MaybeScanReport(Some(report))) = call_pipe_operation(
            pipe,
            Duration::from_secs(2),
            ServiceOperation::GetScanReport {
                job_id: job_id.to_owned(),
            },
        ) {
            return *report;
        }
        thread::sleep(Duration::from_millis(250));
    }
    panic!("timed out waiting for scan report {job_id}");
}

#[test]
fn sprint14_versioned_pipe_and_idempotent_multi_scan_never_block_user() {
    use shieldplus_service::config::user_session_pipe_name;

    // 1. Per-user local session pipe includes sanitized crate version so upgrades never hijack stale services.
    let pipe_for_sid = user_session_pipe_name("S-1-5-21-1000");
    let expected_ver: String = env!("CARGO_PKG_VERSION")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    assert!(
        pipe_for_sid.contains(&expected_ver),
        "expected versioned pipe '{pipe_for_sid}' to include '{expected_ver}'"
    );

    // 2. RuntimeStatus exposes service_version matching CARGO_PKG_VERSION, and duplicate active scan returns existing job cleanly.
    let data_dir = TempDir::new().expect("data dir");
    let work_dir = TempDir::new().expect("work dir");
    let (dir_a, dir_b) = setup_sprint13_scan_fixtures(&work_dir);
    let cfg = test_config(&data_dir);
    let pipe = cfg.pipe_name.clone();
    let mut host = ServiceHost::start(cfg).expect("start service");

    let ServiceReply::RuntimeStatus(status) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::GetRuntimeStatus,
    )
    .expect("runtime status") else {
        panic!("expected RuntimeStatus");
    };
    assert_eq!(
        status.service_version.as_deref(),
        Some(env!("CARGO_PKG_VERSION"))
    );

    let req_a = ScanRequest {
        mode: ScanMode::Custom,
        targets: vec![dir_a.to_string_lossy().into_owned()],
        use_smart_cache: false,
    };
    let req_b = ScanRequest {
        mode: ScanMode::Custom,
        targets: vec![dir_b.to_string_lossy().into_owned()],
        use_smart_cache: false,
    };
    let ServiceReply::MaybeScanProgress(Some(job_a1)) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::StartScan {
            request: req_a.clone(),
        },
    )
    .expect("first start A") else {
        panic!("expected progress A1");
    };
    // Re-launching the exact same active scan focuses existing job cleanly instead of returning a busy error.
    let ServiceReply::MaybeScanProgress(Some(job_a2)) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::StartScan { request: req_a },
    )
    .expect("re-clicking active scan A must not error") else {
        panic!("expected progress A2");
    };
    assert_eq!(job_a1.job_id, job_a2.job_id);

    // Distinct target still launches concurrently alongside job A.
    let ServiceReply::MaybeScanProgress(Some(job_b)) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::StartScan { request: req_b },
    )
    .expect("start distinct scan B") else {
        panic!("expected progress B");
    };
    assert_ne!(job_a1.job_id, job_b.job_id);

    let _ = wait_for_scan_report(&pipe, &job_a1.job_id);
    let _ = wait_for_scan_report(&pipe, &job_b.job_id);
    host.shutdown();
}

#[test]
fn sprint15_firewall_invalid_path_returns_invalid_input_and_not_unauthorized() {
    use shieldplus_service::handlers::dispatch_operation;

    let data_dir = TempDir::new().expect("data dir");
    let cfg = test_config(&data_dir);
    let pipe = cfg.pipe_name.clone();
    let mut host = ServiceHost::start(cfg).expect("start service");

    let ServiceReply::RuntimeStatus(status) = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::GetRuntimeStatus,
    )
    .expect("runtime status") else {
        panic!("expected RuntimeStatus");
    };
    assert_eq!(
        status.service_elevated,
        shieldplus_windows::pipe::is_current_process_admin()
    );

    let admin_caller = CallerIdentity {
        pid: std::process::id(),
        sid: host.ctx.config.service_user_sid.clone(),
        is_admin: true,
        is_same_user: true,
    };
    let std_caller = CallerIdentity {
        pid: std::process::id(),
        sid: host.ctx.config.service_user_sid.clone(),
        is_admin: false,
        is_same_user: true,
    };

    let err = dispatch_operation(
        &host.ctx,
        &admin_caller,
        ServiceOperation::ApplyFirewallRule {
            draft: FirewallRuleDraft {
                id: None,
                name: "Bad Path Rule".to_owned(),
                application_path: "not-a-valid-path.exe".to_owned(),
                direction: FirewallDirection::Outbound,
                action: FirewallAction::Block,
                profile: FirewallProfile::All,
                protocol: "TCP".to_owned(),
                port: Some("443".to_owned()),
                enabled: true,
                expected_revision: None,
            },
        },
    )
    .expect_err("non-absolute firewall path must fail validation");
    assert_eq!(
        err.code,
        ApiErrorCode::InvalidInput,
        "invalid firewall program path must return InvalidInput instead of triggering UAC fallback, got {err:?}"
    );

    let profile_err = authorize_operation(
        &ServiceOperation::EnableFirewallProfile {
            profile: FirewallProfile::Public,
        },
        &std_caller,
        &host.ctx.config.service_user_sid,
        ServiceRuntimeMode::LocalSession,
    )
    .expect_err("non-admin EnableFirewallProfile must require admin");
    assert_eq!(profile_err.code, ApiErrorCode::Unauthorized);
    host.shutdown();
}

#[test]
fn s13r_f05_f06_f08_incident_timeline_rebaseline_missing_attribution_and_network_metadata() {
    use shieldplus_contracts::security_intel::IntegrityBaselineStatus;

    let data_dir = TempDir::new().expect("data dir");
    let work_dir = TempDir::new().expect("work dir");
    let cfg = test_config(&data_dir);
    let pipe = cfg.pipe_name.clone();
    let mut host = ServiceHost::start(cfg).expect("start service");
    let send = |op| call_pipe_operation(&pipe, Duration::from_secs(3), op).expect("pipe reply");

    let target = work_dir.path().join("watched_config.json");
    fs::write(&target, br#"{"policy":"v1"}"#).expect("write v1 baseline fixture");
    let target_str = target.to_string_lossy().into_owned();

    // 1. Approve initial baseline -> Healthy
    let ServiceReply::IntegrityBaselines(initial) =
        send(ServiceOperation::ApproveIntegrityBaseline {
            path: target_str.clone(),
        })
    else {
        panic!("expected IntegrityBaselines");
    };
    assert_eq!(initial.len(), 1);
    assert_eq!(initial[0].status, IntegrityBaselineStatus::Healthy);

    // 2. Modify file -> ModifiedHash + correlated finding + alert with unknown/None PID attribution
    fs::write(&target, br#"{"policy":"v2"}"#).expect("modify baseline fixture");
    let ServiceReply::IntegrityBaselines(drifted) = send(ServiceOperation::CheckIntegrityBaselines)
    else {
        panic!("expected IntegrityBaselines");
    };
    assert_eq!(drifted[0].status, IntegrityBaselineStatus::ModifiedHash);

    let ServiceReply::ProtectionOverview(prot) = send(ServiceOperation::GetProtectionOverview)
    else {
        panic!("expected ProtectionOverview");
    };
    let drift_alert = prot
        .behavioral_alerts
        .iter()
        .find(|a| a.target_path.as_deref() == Some(target_str.as_str()))
        .expect("expected integrity drift alert");
    assert!(
        drift_alert.process_id.is_none(),
        "missing process attribution must stay None instead of fabricating PID"
    );

    let ServiceReply::AdvancedSecurityOverview(adv) =
        send(ServiceOperation::GetAdvancedSecurityOverview)
    else {
        panic!("expected AdvancedSecurityOverview");
    };
    assert!(
        adv.correlated_threats
            .iter()
            .any(|t| t.engines.iter().any(|e| e == "integrityBaseline"))
    );

    // 3. Explicit user rebaseline returns entry to Healthy and logs integrity timeline events
    let ServiceReply::IntegrityBaselines(rebaselined) =
        send(ServiceOperation::ApproveIntegrityBaseline {
            path: target_str.clone(),
        })
    else {
        panic!("expected rebaselined list");
    };
    assert_eq!(rebaselined[0].status, IntegrityBaselineStatus::Healthy);

    // 4. Delete target -> Missing state recorded
    fs::remove_file(&target).expect("remove baseline target");
    let ServiceReply::IntegrityBaselines(missing) = send(ServiceOperation::CheckIntegrityBaselines)
    else {
        panic!("expected missing status");
    };
    assert_eq!(missing[0].status, IntegrityBaselineStatus::Missing);

    // 5. Activity timeline & monitoring reconciliation + metadata-only network visibility
    let ServiceReply::MaybeScanProgress(Some(reconcile_job)) =
        send(ServiceOperation::TriggerMonitoringReconcile)
    else {
        panic!("expected monitoring reconcile scan progress reply");
    };
    let _ = call_pipe_operation(
        &pipe,
        Duration::from_secs(3),
        ServiceOperation::CancelScan {
            job_id: reconcile_job.job_id,
        },
    );
    let ServiceReply::ActivityPage(integrity_events) = send(ServiceOperation::ListActivityEvents {
        category: Some("integrity".to_owned()),
        page: 0,
    }) else {
        panic!("expected ActivityPage");
    };
    assert!(
        integrity_events.entries.len() >= 3,
        "expected approve, drift, rebaseline/missing audit events in timeline"
    );

    let ServiceReply::NetworkOverview(net) = send(ServiceOperation::GetNetworkOverview) else {
        panic!("expected NetworkOverview");
    };
    assert_eq!(net.profiles.len(), 3);
    assert_eq!(net.rules, []);

    host.shutdown();
}

#[test]
fn service_profile_lock_blocks_concurrent_service_on_shared_data_dir_and_releases_on_shutdown() {
    let shared_data = TempDir::new().expect("shared profile data dir");
    let cfg_a = test_config(&shared_data);
    let pipe_a = cfg_a.pipe_name.clone();
    let mut cfg_b = test_config(&shared_data);
    cfg_b.pipe_name = format!(r"\\.\pipe\ShieldPlusTest-{}", Uuid::new_v4());
    let pipe_b = cfg_b.pipe_name.clone();

    let mut host_a = ServiceHost::start(cfg_a).expect("first service acquires profile lock");

    let conflict = match ServiceHost::start(cfg_b.clone()) {
        Ok(mut unexpected) => {
            unexpected.shutdown();
            panic!("second service sharing data_dir must fail profile lock")
        }
        Err(err) => err,
    };
    assert!(
        conflict.contains("already owns"),
        "expected profile lock message, got: {conflict}"
    );

    assert!(matches!(
        call_pipe_operation(
            &pipe_a,
            Duration::from_secs(3),
            ServiceOperation::GetRuntimeStatus
        ),
        Ok(ServiceReply::RuntimeStatus(_))
    ));

    host_a.shutdown();
    drop(host_a);

    let mut host_b =
        ServiceHost::start(cfg_b).expect("second service acquires lock after shutdown");
    assert!(matches!(
        call_pipe_operation(
            &pipe_b,
            Duration::from_secs(3),
            ServiceOperation::GetRuntimeStatus
        ),
        Ok(ServiceReply::RuntimeStatus(_))
    ));
    host_b.shutdown();
}
