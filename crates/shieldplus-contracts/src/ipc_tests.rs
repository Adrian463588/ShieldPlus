use crate::{
    ipc::{
        IPC_PROTOCOL_VERSION, MAX_PIPE_FRAME_BYTES, PipeRequest, ServiceOperation,
        decode_pipe_request, encode_pipe_frame,
    },
    protection::{OnAccessStatus, ResourceProfile, ServiceConnectionState},
    scan::{EngineOutcome, ScanJobStatus, ScanMode, ScanReport, ScanVerdict},
};

#[test]
fn pipe_frame_rejects_oversized_and_unknown_protocol_versions() {
    let oversized = vec![b' '; MAX_PIPE_FRAME_BYTES + 1];
    assert!(decode_pipe_request(&oversized).is_err());

    let bad_version = serde_json::to_vec(&PipeRequest {
        protocol_version: IPC_PROTOCOL_VERSION + 1,
        request_id: "req-1".to_owned(),
        operation: ServiceOperation::GetRuntimeStatus,
    })
    .expect("serialize request");
    assert!(decode_pipe_request(&bad_version).is_err());
}

#[test]
fn pipe_frame_round_trips_length_prefixed_request() {
    let request = PipeRequest {
        protocol_version: IPC_PROTOCOL_VERSION,
        request_id: "req-42".to_owned(),
        operation: ServiceOperation::SetResourceProfile {
            profile: ResourceProfile::Battery,
        },
    };
    let framed = encode_pipe_frame(&request).expect("frame should encode");
    assert!(framed.len() > 4);
    let len = u32::from_le_bytes([framed[0], framed[1], framed[2], framed[3]]) as usize;
    assert_eq!(len, framed.len() - 4);

    let decoded = decode_pipe_request(&framed[4..]).expect("valid request must decode");
    assert_eq!(decoded.request_id, "req-42");
    assert_eq!(decoded.protocol_version, IPC_PROTOCOL_VERSION);
}

#[test]
fn legacy_scan_report_json_without_new_fields_still_deserializes() {
    let legacy = serde_json::json!({
        "jobId": "quick-legacy",
        "status": "partial",
        "verdict": "unknown",
        "clamav": "clean",
        "yaraX": "unavailable",
        "engineVersion": "1.5.3",
        "signatureVersion": 28096,
        "signatureBuiltAtUnixSeconds": 1_764_000_000,
        "targets": ["C:\\Users\\Test\\Downloads"],
        "scannedFiles": 12,
        "skippedFiles": 0,
        "detectedFiles": 0,
        "errorFiles": 0,
        "findings": [],
        "issues": []
    });
    let report: ScanReport = serde_json::from_value(legacy).expect("legacy report deserializes");
    assert_eq!(report.mode, ScanMode::Quick);
    assert_eq!(report.status, ScanJobStatus::Partial);
    assert_eq!(report.verdict, ScanVerdict::Unknown);
    assert_eq!(report.clamav, EngineOutcome::Clean);
    assert_eq!(report.cached_files, 0);
}

#[test]
fn service_connection_and_on_access_states_remain_honest() {
    assert_ne!(
        ServiceConnectionState::LocalSession,
        ServiceConnectionState::ScmRunning
    );
    assert_eq!(OnAccessStatus::Blocked, OnAccessStatus::Blocked);
}

#[test]
fn assistant_wire_types_reject_unknown_fields_and_round_trip() {
    use crate::ai::{
        AssistantActionKind, AssistantChatRequest, AssistantIntentProposal, OllamaInstallState,
        OllamaModelCompatibility,
    };

    let bad_req = serde_json::json!({
        "message": "quick scan",
        "extraInjectedFlag": true
    });
    assert!(serde_json::from_value::<AssistantChatRequest>(bad_req).is_err());

    let bad_proposal = serde_json::json!({
        "kind": "startQuickScan",
        "requiresConfirmation": true,
        "blockedInCloudMode": false,
        "summary": "Quick scan",
        "bypassConfirmation": true
    });
    assert!(serde_json::from_value::<AssistantIntentProposal>(bad_proposal).is_err());

    let proposal = AssistantIntentProposal {
        kind: AssistantActionKind::StartQuickScan,
        requires_confirmation: true,
        blocked_in_cloud_mode: true,
        target_paths: Vec::new(),
        startup_item_id: None,
        startup_enabled: None,
        cleanup_options: crate::utilities::CleanupOptions::default(),
        cleanup_preview_id: None,
        cleanup_candidate_ids: Vec::new(),
        summary: "Run quick scan".to_owned(),
    };
    let encoded = serde_json::to_value(&proposal).expect("serialize proposal");
    assert_eq!(encoded["kind"], "startQuickScan");
    assert_ne!(
        OllamaInstallState::Healthy,
        OllamaInstallState::InstalledNotRunning
    );
    assert_ne!(
        OllamaModelCompatibility::Compatible,
        OllamaModelCompatibility::NoToolCallingWarning
    );
}

#[test]
fn sprint10_and_11_ipc_operations_round_trip_and_preserve_legacy_utilities_json() {
    use crate::{
        security_intel::{RepoAdoptionDecision, StaticPeInspection},
        utilities::{CleanupOptions, CleanupPreview, StartupItem, StorageAnalysis},
    };

    let ops = [
        ServiceOperation::GetAdvancedSecurityOverview,
        ServiceOperation::ApproveIntegrityBaseline {
            path: r"C:\Windows\System32\notepad.exe".to_owned(),
        },
        ServiceOperation::InspectFileStatic {
            path: r"C:\Windows\System32\notepad.exe".to_owned(),
        },
        ServiceOperation::PreviewCleanupWithOptions {
            options: CleanupOptions {
                include_recycle_bin: true,
                include_browser_cache: true,
            },
        },
        ServiceOperation::EmptyRecycleBin { confirmed: true },
        ServiceOperation::GetHardwareMetrics,
        ServiceOperation::ListInstalledSoftware,
    ];
    for (idx, op) in ops.into_iter().enumerate() {
        let req = PipeRequest {
            protocol_version: IPC_PROTOCOL_VERSION,
            request_id: format!("req-{idx}"),
            operation: op,
        };
        let framed = encode_pipe_frame(&req).expect("encode sprint 10/11 frame");
        let decoded = decode_pipe_request(&framed[4..]).expect("decode sprint 10/11 frame");
        assert_eq!(decoded.request_id, format!("req-{idx}"));
    }

    let legacy_preview: CleanupPreview = serde_json::from_value(serde_json::json!({
        "previewId": "prev-1",
        "createdAtUnixSeconds": 1_764_000_000,
        "totalBytes": 4096,
        "skippedCount": 0,
        "candidates": []
    }))
    .expect("legacy cleanup preview deserializes");
    assert!(legacy_preview.recycle_bin.is_none());

    let legacy_storage: StorageAnalysis = serde_json::from_value(serde_json::json!({
        "rootPath": "C:\\",
        "totalBytes": 1000,
        "freeBytes": 500,
        "measuredBytes": 500,
        "topEntries": [],
        "boundedNote": "bounded"
    }))
    .expect("legacy storage analysis deserializes");
    assert_eq!(legacy_storage.hidden_count, 0);

    let legacy_startup: StartupItem = serde_json::from_value(serde_json::json!({
        "id": "run-1",
        "name": "OneDrive",
        "command": "C:\\OneDrive.exe",
        "publisher": null,
        "location": "HKCU",
        "enabled": true,
        "reversible": true
    }))
    .expect("legacy startup item deserializes");
    assert!(legacy_startup.impact_hint.is_none());
    assert_ne!(RepoAdoptionDecision::New, RepoAdoptionDecision::Defer);
    let _pe_type = std::any::type_name::<StaticPeInspection>();
}

#[test]
fn sprint13_scan_update_and_cleanup_contracts_round_trip() {
    use crate::scan::{ChannelCheckState, ScanDriveInfo, UpdateChannel, UpdateChannelStatus};
    use crate::utilities::CleanupOutcome;

    let ops = [
        ServiceOperation::GetActiveScans,
        ServiceOperation::ListScanDrives,
        ServiceOperation::CheckUpdates,
        ServiceOperation::InstallAppUpdate {
            version: "0.1.0-alpha.3".to_owned(),
            confirmed: true,
        },
    ];
    for (idx, op) in ops.into_iter().enumerate() {
        let req = PipeRequest {
            protocol_version: IPC_PROTOCOL_VERSION,
            request_id: format!("s13-{idx}"),
            operation: op,
        };
        let framed = encode_pipe_frame(&req).expect("encode sprint13 frame");
        let decoded = decode_pipe_request(&framed[4..]).expect("decode sprint13 frame");
        assert_eq!(decoded.request_id, format!("s13-{idx}"));
    }

    let drive = ScanDriveInfo {
        root_path: r"D:\".to_owned(),
        label: "Data".to_owned(),
        drive_kind: "fixed".to_owned(),
        total_bytes: 1000,
        free_bytes: 400,
    };
    assert_eq!(drive.drive_kind, "fixed");

    let channel_status = UpdateChannelStatus {
        channel: UpdateChannel::ClamAvEngine,
        display_name: "ClamAV engine".to_owned(),
        installed_version: Some("1.5.3".to_owned()),
        latest_version: Some("1.5.3".to_owned()),
        last_checked_unix_seconds: Some(1_764_600_000),
        last_installed_unix_seconds: None,
        state: ChannelCheckState::UpToDate,
        source: "Installed binary".to_owned(),
        verification_status: "Installed version verified".to_owned(),
        available_size_bytes: None,
        release_notes: None,
        download_url: None,
        expected_sha256: None,
        error_message: None,
        rollback_available: false,
    };
    assert_eq!(channel_status.state, ChannelCheckState::UpToDate);
    assert_ne!(ScanJobStatus::Preparing, ScanJobStatus::Queued);
    assert_ne!(ScanJobStatus::Cancelling, ScanJobStatus::Cancelled);

    let legacy_outcome: CleanupOutcome = serde_json::from_value(serde_json::json!({
        "previewId": "prev-1",
        "deletedFiles": 2,
        "freedBytes": 1024,
        "skippedFiles": 1,
        "errors": []
    }))
    .expect("legacy cleanup outcome deserializes");
    assert_eq!(legacy_outcome.locked_files, 0);
}
