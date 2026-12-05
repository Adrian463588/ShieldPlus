use rusqlite::Connection;
use shieldplus_contracts::{
    ipc::SettingsPatch,
    scan::{
        ChannelCheckState, EngineOutcome, ExclusionEntry, ExclusionKind, QuarantineItem,
        QuarantineState, ScanEngine, ScanFinding, ScanJobStatus, ScanMode, ScanReport, ScanVerdict,
        UpdateChannel, UpdateChannelStatus, UpdateGeneration,
    },
};
use shieldplus_storage::{SmartCacheRecord, Storage, StorageError};

#[test]
fn migrates_legacy_v1_database_without_losing_prior_scan_reports() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("legacy.sqlite3");
    {
        let conn = Connection::open(&db_path).expect("open v1 db");
        conn.execute_batch(
            "CREATE TABLE scan_job (
                id TEXT PRIMARY KEY NOT NULL, mode TEXT NOT NULL, scope_json TEXT NOT NULL,
                status TEXT NOT NULL, created_at INTEGER NOT NULL, started_at INTEGER NOT NULL,
                ended_at INTEGER NOT NULL, generation TEXT, scanned INTEGER NOT NULL,
                skipped INTEGER NOT NULL, detected INTEGER NOT NULL, errors INTEGER NOT NULL,
                report_format_version INTEGER NOT NULL, report_json TEXT NOT NULL
            );
            CREATE TABLE scan_result (
                id INTEGER PRIMARY KEY, job_id TEXT NOT NULL, file_identity TEXT, path TEXT,
                sha256 TEXT, verdict TEXT NOT NULL, reason TEXT, coverage_json TEXT NOT NULL, timestamp INTEGER NOT NULL
            );
            CREATE TABLE detection (
                id INTEGER PRIMARY KEY, result_id INTEGER NOT NULL, engine TEXT NOT NULL,
                rule_id TEXT NOT NULL, severity TEXT, confidence REAL, action_state TEXT NOT NULL
            );
            INSERT INTO scan_job VALUES ('v1-job', 'quick', '[]', 'partial', 100, 100, 101, '1.5.3:28096', 3, 0, 0, 0, 1,
                '{\"jobId\":\"v1-job\",\"status\":\"partial\",\"verdict\":\"unknown\",\"clamav\":\"clean\",\"yaraX\":\"unavailable\",\"engineVersion\":\"1.5.3\",\"signatureVersion\":28096,\"signatureBuiltAtUnixSeconds\":1764000000,\"targets\":[],\"scannedFiles\":3,\"skippedFiles\":0,\"detectedFiles\":0,\"errorFiles\":0,\"findings\":[],\"issues\":[]}'
            );
            PRAGMA user_version = 1;",
        )
        .expect("seed v1");
    }

    let store = Storage::open(&db_path).expect("migrate v1 to v4");
    assert_eq!(store.schema_version().expect("schema version"), 4);
    let loaded = store
        .latest_scan_report()
        .expect("read migrated report")
        .expect("report exists");
    assert_eq!(loaded.job_id, "v1-job");
    assert_eq!(loaded.scanned_files, 3);
}

#[test]
fn quarantine_journal_smart_cache_exclusions_and_settings_concurrency_work() {
    let store = Storage::open_in_memory().expect("open memory store");
    let report = ScanReport {
        job_id: "job-1".to_owned(),
        mode: ScanMode::Custom,
        status: ScanJobStatus::Partial,
        verdict: ScanVerdict::Detected,
        clamav: EngineOutcome::Detected,
        yara_x: EngineOutcome::Clean,
        engine_version: Some("1.5.3".to_owned()),
        signature_version: Some(28_096),
        signature_built_at_unix_seconds: Some(1_764_000_000),
        yara_generation: Some("1".to_owned()),
        targets: vec![r"C:\fixture".to_owned()],
        scanned_files: 5,
        files_analyzed: 5,
        skipped_files: 0,
        detected_files: 1,
        quarantined_files: 0,
        failed_quarantines: 0,
        error_files: 0,
        cached_files: 0,
        started_at_unix_seconds: 1_764_000_000,
        ended_at_unix_seconds: 1_764_000_005,
        findings: vec![ScanFinding {
            engine: ScanEngine::ClamAv,
            path: r"C:\fixture\eicar.txt".to_owned(),
            signature: "Win.Test.EICAR".to_owned(),
            sha256: Some("abc123".to_owned()),
        }],
        issues: Vec::new(),
    };
    store
        .save_scan_report(&report, 1_764_000_000)
        .expect("save report");

    let item = QuarantineItem {
        id: "q-1".to_owned(),
        vault_id: "vault-1".to_owned(),
        original_path: r"C:\fixture\eicar.txt".to_owned(),
        sha256: "abc123".to_owned(),
        size_bytes: 68,
        engine: ScanEngine::ClamAv,
        signature: "Win.Test.EICAR".to_owned(),
        state: QuarantineState::Pending,
        created_at_unix_seconds: 1_764_000_010,
        restored_at_unix_seconds: None,
    };
    let jid = store
        .begin_quarantine_pending(&item)
        .expect("begin journal");
    assert_eq!(
        store.pending_quarantine_journals().expect("pending").len(),
        1
    );
    store
        .commit_quarantine_isolated("q-1", &jid)
        .expect("commit journal");
    assert_eq!(
        store
            .pending_quarantine_journals()
            .expect("no pending")
            .len(),
        0
    );
}

#[test]
fn smart_cache_and_exclusions_optimistic_concurrency_work() {
    let store = Storage::open_in_memory().expect("open memory store");

    store
        .upsert_smart_cache(&SmartCacheRecord {
            file_identity: "1:99".to_owned(),
            volume_serial: 1,
            file_index: 99,
            size_bytes: 100,
            modified_unix_seconds: 500,
            sha256: "deadbeef".to_owned(),
            generation_key: "gen-1".to_owned(),
            verdict: ScanVerdict::Clean,
        })
        .expect("cache insert");
    assert_eq!(
        store
            .lookup_smart_cache("1:99", 100, 500, "deadbeef", "gen-1")
            .expect("lookup"),
        Some(ScanVerdict::Clean)
    );
    assert_eq!(
        store
            .lookup_smart_cache("1:99", 100, 500, "deadbeef", "gen-2")
            .expect("invalidated on gen change"),
        None
    );

    let next_rev = store
        .add_exclusion(
            &ExclusionEntry {
                id: "ex-1".to_owned(),
                kind: ExclusionKind::Path,
                value: r"C:\fixture\safe.txt".to_owned(),
                reason: "Verified test fixture".to_owned(),
                actor: "admin".to_owned(),
                revision: 1,
                created_at_unix_seconds: 1_764_000_020,
            },
            1,
        )
        .expect("add exclusion");
    assert_eq!(next_rev, 2);
    assert!(matches!(
        store.remove_exclusion("ex-1", 1),
        Err(StorageError::RevisionConflict)
    ));
    // Smart cache invalidated when exclusion changed
    assert_eq!(
        store
            .lookup_smart_cache("1:99", 100, 500, "deadbeef", "gen-1")
            .expect("cache invalidated"),
        None
    );
}

#[test]
fn generation_rollback_and_settings_concurrency_work() {
    let store = Storage::open_in_memory().expect("open memory store");
    store
        .activate_generation(&UpdateGeneration {
            id: "yara-1".to_owned(),
            channel: UpdateChannel::YaraRules,
            version: "1.0.0".to_owned(),
            signature_version: Some(1),
            source: "bundled".to_owned(),
            manifest_hash: "h1".to_owned(),
            verified_at_unix_seconds: 100,
            active: true,
        })
        .expect("gen 1");
    store
        .activate_generation(&UpdateGeneration {
            id: "yara-2".to_owned(),
            channel: UpdateChannel::YaraRules,
            version: "1.0.1".to_owned(),
            signature_version: Some(2),
            source: "offline".to_owned(),
            manifest_hash: "h2".to_owned(),
            verified_at_unix_seconds: 200,
            active: true,
        })
        .expect("gen 2");
    let rolled = store
        .rollback_generation(UpdateChannel::YaraRules)
        .expect("rollback");
    assert_eq!(rolled.id, "yara-1");

    // Settings optimistic concurrency
    let updated = store
        .update_settings(
            &SettingsPatch {
                theme: Some("dark".to_owned()),
                ..SettingsPatch::default()
            },
            1,
        )
        .expect("update settings");
    assert_eq!(updated.revision, 2);
    assert!(matches!(
        store.update_settings(&SettingsPatch::default(), 1),
        Err(StorageError::RevisionConflict)
    ));
}

#[test]
fn integrity_baselines_canary_state_and_correlated_threats_persist_cleanly() {
    use shieldplus_contracts::security_intel::{
        CanaryState, CanaryStatus, IntegrityBaselineEntry, IntegrityBaselineStatus,
        SignatureTrustStatus,
    };

    let store = Storage::open_in_memory().expect("open memory store");
    let baseline = IntegrityBaselineEntry {
        id: "base-1".to_owned(),
        path: r"C:\Windows\System32\notepad.exe".to_owned(),
        sha256: "deadbeef".to_owned(),
        size_bytes: 1024,
        signature_status: SignatureTrustStatus::Verified,
        publisher: Some("Microsoft Windows".to_owned()),
        status: IntegrityBaselineStatus::Healthy,
        approved_at_unix_seconds: 100,
        last_checked_unix_seconds: 100,
    };
    store
        .upsert_integrity_baseline(&baseline)
        .expect("save baseline");
    assert_eq!(store.list_integrity_baselines().expect("list").len(), 1);
    store
        .update_integrity_baseline_status(
            "base-1",
            IntegrityBaselineStatus::ModifiedHash,
            SignatureTrustStatus::Verified,
            200,
        )
        .expect("update status");
    assert_eq!(
        store.list_integrity_baselines().expect("list")[0].status,
        IntegrityBaselineStatus::ModifiedHash
    );

    let canary = CanaryState {
        enabled: true,
        directory: Some(r"C:\fixture\canary".to_owned()),
        canary_files: vec![r"C:\fixture\canary\.shieldplus_canary_1.txt".to_owned()],
        status: CanaryStatus::ArmedAlertOnly,
        last_event_unix_seconds: None,
        last_event_detail: None,
    };
    store.save_canary_state(&canary).expect("save canary");
    assert!(store.get_canary_state().expect("get canary").enabled);

    store
        .record_correlated_finding(
            r"C:\fixture\eicar.txt",
            Some("samehash"),
            "clamAv",
            "Win.Test.EICAR",
            "high",
            100,
        )
        .expect("correlate clamav");
    store
        .record_correlated_finding(
            r"C:\fixture\eicar.txt",
            Some("samehash"),
            "yaraX",
            "Eicar_Test_Rule",
            "high",
            105,
        )
        .expect("correlate yarax");
    let correlated = store.list_correlated_threats(10).expect("list correlated");
    assert_eq!(correlated.len(), 1);
    assert_eq!(correlated[0].engines.len(), 2);
    assert_eq!(correlated[0].hit_count, 2);

    store
        .remove_integrity_baseline("base-1")
        .expect("remove baseline");
    assert_eq!(store.list_integrity_baselines().expect("empty").len(), 0);
}

#[test]
fn delayed_correlation_preserves_latest_evidence_and_expands_time_window() {
    let store = Storage::open_in_memory().expect("open memory store");
    let sha256 = "a".repeat(64);
    store
        .record_correlated_finding(
            "newer.txt",
            Some(&sha256),
            "clamAv",
            "Latest",
            "medium",
            200,
        )
        .expect("save current observation");
    store
        .record_correlated_finding("older.txt", Some(&sha256), "yaraX", "Delayed", "high", 100)
        .expect("save delayed observation");
    let records = store
        .list_correlated_threats(10)
        .expect("list observations");
    let evidence = &records[0];
    assert_eq!(records.len(), 1);
    assert_eq!(evidence.first_seen_unix_seconds, 100);
    assert_eq!(evidence.last_seen_unix_seconds, 200);
    assert_eq!(evidence.subject_path, "newer.txt");
    assert!(evidence.summary.contains("Latest"));
    assert_eq!(evidence.engines.len(), 2);
    assert_eq!(evidence.hit_count, 2);
    assert_eq!(evidence.severity, "high");
}

#[test]
fn sprint13_v4_update_channel_state_and_extended_scan_report_persist() {
    let store = Storage::open_in_memory().expect("open memory store");
    assert_eq!(store.schema_version().expect("schema version"), 4);

    let channel_status = UpdateChannelStatus {
        channel: UpdateChannel::ClamAvEngine,
        display_name: "ClamAV engine".to_owned(),
        installed_version: Some("1.5.2".to_owned()),
        latest_version: Some("1.5.3".to_owned()),
        last_checked_unix_seconds: Some(1_764_001_000),
        last_installed_unix_seconds: Some(1_763_900_000),
        state: ChannelCheckState::UpdateAvailable,
        source: "clamav-github".to_owned(),
        verification_status: "verified".to_owned(),
        available_size_bytes: Some(25_000_000),
        release_notes: Some("Security release".to_owned()),
        download_url: Some("https://github.com/Cisco-Talos/clamav/releases".to_owned()),
        expected_sha256: Some("0123456789abcdef".to_owned()),
        error_message: None,
        rollback_available: false,
    };
    store
        .upsert_channel_state(&channel_status)
        .expect("upsert channel state");
    let listed = store.list_channel_states().expect("list channel states");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].channel, UpdateChannel::ClamAvEngine);
    assert_eq!(listed[0].state, ChannelCheckState::UpdateAvailable);
    assert_eq!(listed[0].installed_version.as_deref(), Some("1.5.2"));
    assert_eq!(listed[0].latest_version.as_deref(), Some("1.5.3"));

    let report = ScanReport {
        job_id: "job-s13".to_owned(),
        mode: ScanMode::Quick,
        status: ScanJobStatus::Completed,
        verdict: ScanVerdict::Detected,
        clamav: EngineOutcome::Detected,
        yara_x: EngineOutcome::Clean,
        engine_version: Some("1.5.2".to_owned()),
        signature_version: Some(28_096),
        signature_built_at_unix_seconds: Some(1_764_000_000),
        yara_generation: Some("1".to_owned()),
        targets: vec![r"C:\fixture".to_owned()],
        scanned_files: 12,
        files_analyzed: 10,
        skipped_files: 0,
        detected_files: 2,
        quarantined_files: 1,
        failed_quarantines: 1,
        error_files: 0,
        cached_files: 2,
        started_at_unix_seconds: 1_764_000_000,
        ended_at_unix_seconds: 1_764_000_010,
        findings: Vec::new(),
        issues: Vec::new(),
    };
    store
        .save_scan_report(&report, 1_764_000_010)
        .expect("save report");
    let latest = store.latest_scan_report().expect("latest").expect("some");
    assert_eq!(latest.files_analyzed, 10);
    assert_eq!(latest.quarantined_files, 1);
    assert_eq!(latest.failed_quarantines, 1);
}

#[test]
fn smart_cache_bulk_batch_upsert_and_map_lookup() {
    let store = Storage::open_in_memory().expect("open memory store");
    let records = vec![
        SmartCacheRecord {
            file_identity: "1:101".to_owned(),
            volume_serial: 1,
            file_index: 101,
            size_bytes: 512,
            modified_unix_seconds: 1_764_000_000,
            sha256: "aaa".to_owned(),
            generation_key: "yara=1;clamav=28096;exc=1".to_owned(),
            verdict: ScanVerdict::Clean,
        },
        SmartCacheRecord {
            file_identity: "1:102".to_owned(),
            volume_serial: 1,
            file_index: 102,
            size_bytes: 256,
            modified_unix_seconds: 1_764_000_001,
            sha256: "bbb".to_owned(),
            generation_key: "yara=1;clamav=28095;exc=1".to_owned(),
            verdict: ScanVerdict::Clean,
        },
        SmartCacheRecord {
            file_identity: "1:103".to_owned(),
            volume_serial: 1,
            file_index: 103,
            size_bytes: 128,
            modified_unix_seconds: 1_764_000_002,
            sha256: "ccc".to_owned(),
            generation_key: "yara=1;clamav=28096;exc=1".to_owned(),
            verdict: ScanVerdict::Detected,
        },
    ];
    store
        .upsert_smart_cache_batch(&records)
        .expect("batch upsert smart cache");

    let map = store
        .load_clean_smart_cache_map("yara=1;clamav=28096;exc=1")
        .expect("load smart cache map");
    assert_eq!(map.len(), 1);
    let rec = map.get("1:101").expect("clean record from matching gen");
    assert_eq!(rec.sha256, "aaa");
    assert_eq!(rec.size_bytes, 512);
    assert_eq!(rec.modified_unix_seconds, 1_764_000_000);
}
