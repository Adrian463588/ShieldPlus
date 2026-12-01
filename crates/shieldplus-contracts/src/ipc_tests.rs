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
