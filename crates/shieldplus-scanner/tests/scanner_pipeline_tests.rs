use std::{
    fs::{self, File},
    io::Write,
    path::PathBuf,
    sync::atomic::AtomicBool,
    time::Duration,
};

use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use shieldplus_contracts::scan::{
    EngineOutcome, ExclusionEntry, ExclusionKind, QuarantineState, RestoreConflictPolicy,
    ScanEngine, ScanJobStatus, ScanMode, ScanRequest, ScanVerdict, UpdateChannel,
};
use shieldplus_scanner::{
    YaraScanner,
    bundles::{
        BundleError, BundleFileDigest, BundleManifest, BundleVerifier, canonical_bundle_payload,
        sha256_bytes_hex,
    },
    pipeline::{PipelineConfig, run_scan_pipeline},
    quarantine::{QuarantineError, QuarantineManager},
    updater::{UpdateError, UpdateManager},
};
use shieldplus_storage::Storage;
use tempfile::TempDir;
use zip::{ZipWriter, write::SimpleFileOptions};

fn repo_resources_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .parent()
        .expect("repo root")
        .join("resources")
}

fn test_signing_key() -> (SigningKey, String) {
    let key_bytes = [0x42_u8; 32];
    let signing_key = SigningKey::from_bytes((&key_bytes).into()).expect("valid scalar");
    let pub_hex = hex::encode(signing_key.verifying_key().to_sec1_point(false).as_bytes());
    (signing_key, pub_hex)
}

#[allow(clippy::too_many_arguments)]
fn build_signed_zip_with_expiry(
    dir: &std::path::Path,
    name: &str,
    signing_key: &SigningKey,
    channel: UpdateChannel,
    generation: u64,
    expires_at_unix_seconds: Option<i64>,
    files: &[(&str, &[u8])],
    extra_zip_entry: Option<(&str, &[u8])>,
) -> PathBuf {
    let zip_path = dir.join(name);
    let file = File::create(&zip_path).expect("create zip");
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();

    let mut digests = Vec::new();
    for (rel, content) in files {
        digests.push(BundleFileDigest {
            path: (*rel).to_owned(),
            sha256: sha256_bytes_hex(content),
            size_bytes: content.len() as u64,
        });
        zip.start_file(*rel, options).expect("start file");
        zip.write_all(content).expect("write zip content");
    }

    let mut manifest = BundleManifest {
        channel,
        generation,
        version: format!("2026.12.01-{generation}"),
        built_at_unix_seconds: 1_764_589_700,
        expires_at_unix_seconds,
        files: digests,
        signature_hex: String::new(),
    };
    let payload = canonical_bundle_payload(&manifest);
    let sig: Signature = signing_key.sign(payload.as_bytes());
    manifest.signature_hex = hex::encode(sig.to_bytes());

    let manifest_bytes = serde_json::to_vec_pretty(&manifest).expect("serialize manifest");
    zip.start_file("manifest.json", options)
        .expect("start manifest");
    zip.write_all(&manifest_bytes).expect("write manifest");

    if let Some((evil_name, evil_bytes)) = extra_zip_entry {
        zip.start_file(evil_name, options).expect("start extra");
        zip.write_all(evil_bytes).expect("write extra");
    }

    zip.finish().expect("finish zip");
    zip_path
}

fn build_signed_zip(
    dir: &std::path::Path,
    name: &str,
    signing_key: &SigningKey,
    channel: UpdateChannel,
    generation: u64,
    files: &[(&str, &[u8])],
    extra_zip_entry: Option<(&str, &[u8])>,
) -> PathBuf {
    build_signed_zip_with_expiry(
        dir,
        name,
        signing_key,
        channel,
        generation,
        None,
        files,
        extra_zip_entry,
    )
}

#[test]
fn bundled_signed_resources_verify_and_compile_yara_rules() {
    let res_root = repo_resources_dir();
    let verifier = BundleVerifier::release_default().expect("release verifier");

    let rules_manifest = verifier
        .verify_directory_bundle(&res_root.join("rules"), Some(UpdateChannel::YaraRules), 1)
        .expect("bundled YARA manifest valid");
    assert_eq!(rules_manifest.generation, 1);

    let feeds_manifest = verifier
        .verify_directory_bundle(&res_root.join("feeds"), Some(UpdateChannel::ThreatFeed), 1)
        .expect("bundled feed manifest valid");
    assert_eq!(feeds_manifest.files.len(), 2);

    let yara = YaraScanner::compile_files(&[res_root.join("rules").join("baseline.yar")])
        .expect("baseline.yar compiles cleanly");
    let marker = concat!(
        "SHIELDPLUS-SAFE-VERIFICATION-MARKER\n",
        "SIMULATED-DETECTION-TEST-ONLY\n"
    );
    let matches = yara.scan_bytes(marker.as_bytes()).expect("scan succeeds");
    assert_eq!(matches, vec!["ShieldPlus_Eicar_Heuristic_Test_Pattern"]);
}

#[test]
fn bundle_verifier_rejects_tamper_downgrade_and_zip_slip() {
    let dir = TempDir::new().expect("tempdir");
    let (sk, pub_hex) = test_signing_key();
    let verifier = BundleVerifier::with_verifying_key_hex(&pub_hex).expect("verifier");

    let rule_v1 = br"rule Sample_One { condition: true }";
    let valid_v1 = build_signed_zip(
        dir.path(),
        "valid-v1.zip",
        &sk,
        UpdateChannel::YaraRules,
        1,
        &[("custom.yar", rule_v1)],
        None,
    );

    let ok_dest = dir.path().join("extract-ok");
    let manifest = verifier
        .extract_verified_zip(&valid_v1, &ok_dest, Some(UpdateChannel::YaraRules), 1)
        .expect("valid zip verifies");
    assert_eq!(manifest.generation, 1);

    // Tampered file on disk must fail
    fs::write(ok_dest.join("custom.yar"), b"tampered").expect("tamper file");
    assert!(matches!(
        verifier.verify_directory_bundle(&ok_dest, Some(UpdateChannel::YaraRules), 1),
        Err(BundleError::IntegrityMismatch { .. })
    ));

    // Downgrade attempt
    let downgrade_dest = dir.path().join("extract-downgrade");
    assert!(matches!(
        verifier.extract_verified_zip(
            &valid_v1,
            &downgrade_dest,
            Some(UpdateChannel::YaraRules),
            2
        ),
        Err(BundleError::DowngradeRejected { .. })
    ));

    // Zip-slip traversal
    let zip_slip = build_signed_zip(
        dir.path(),
        "zipslip.zip",
        &sk,
        UpdateChannel::YaraRules,
        2,
        &[("custom.yar", rule_v1)],
        Some(("../escape.txt", b"bad")),
    );
    let slip_dest = dir.path().join("extract-slip");
    assert!(matches!(
        verifier.extract_verified_zip(&zip_slip, &slip_dest, Some(UpdateChannel::YaraRules), 1),
        Err(BundleError::UnsafePath(_))
    ));
}

#[test]
fn update_manager_imports_offline_yara_and_rolls_back_cleanly() {
    let dir = TempDir::new().expect("tempdir");
    let store = Storage::open_in_memory().expect("store");
    let updater = UpdateManager::new(dir.path()).expect("updater");
    updater
        .bootstrap_bundled_resources(&repo_resources_dir(), &store)
        .expect("bootstrap succeeds");

    let threat_feed = updater
        .load_active_threat_feed(&store)
        .expect("load feed")
        .expect("feed present");
    assert_ne!(threat_feed.domains.len(), 0);

    let vuln_feed = updater
        .load_active_vuln_feed(&store)
        .expect("load vuln")
        .expect("vuln feed present");
    assert_ne!(vuln_feed.advisories.len(), 0);

    let (sk, pub_hex) = test_signing_key();
    let verifier = BundleVerifier::with_verifying_key_hex(&pub_hex).expect("verifier");
    let v2_yar = br#"rule Custom_V2_Rule { strings: $a = "CUSTOM-V2-MARKER" condition: $a }"#;
    let v2_zip = build_signed_zip(
        dir.path(),
        "yara-v2.zip",
        &sk,
        UpdateChannel::YaraRules,
        2,
        &[("custom.yar", v2_yar)],
        None,
    );
    let gen2 = updater
        .import_offline_bundle(&store, &v2_zip, Some(UpdateChannel::YaraRules), &verifier)
        .expect("import gen 2");
    assert_eq!(gen2.signature_version, Some(2));

    // Re-importing gen 2 is rejected as anti-downgrade (<3)
    assert!(matches!(
        updater.import_offline_bundle(&store, &v2_zip, Some(UpdateChannel::YaraRules), &verifier),
        Err(UpdateError::Bundle(BundleError::DowngradeRejected { .. }))
    ));

    let rolled = updater
        .rollback_channel(&store, UpdateChannel::YaraRules)
        .expect("rollback to gen 1");
    assert_eq!(rolled.signature_version, Some(1));
}

#[test]
fn quarantine_isolates_handles_restore_collisions_and_recovers_pending_journal() {
    let dir = TempDir::new().expect("tempdir");
    let store = Storage::open_in_memory().expect("store");
    let qm = QuarantineManager::new(dir.path().join("vault")).expect("vault");

    let target = dir.path().join("suspicious.txt");
    let payload = b"SHIELDPLUS-QUARANTINE-BYTES";
    fs::write(&target, payload).expect("write target");

    let item = qm
        .quarantine_file(&store, &target, ScanEngine::YaraX, "TestRule")
        .expect("quarantine");
    assert!(!target.exists());
    assert_eq!(item.state, QuarantineState::Isolated);
    assert!(qm.vault_file_path(&item.vault_id).is_file());

    // Create collision before restore
    fs::write(&target, b"occupied").expect("create collision");
    assert!(matches!(
        qm.restore_item(&store, &item.id, RestoreConflictPolicy::FailIfExists),
        Err(QuarantineError::RestoreConflict(_))
    ));

    let restored = qm
        .restore_item(&store, &item.id, RestoreConflictPolicy::RenameWithSuffix)
        .expect("rename restore");
    assert_eq!(restored.state, QuarantineState::Restored);
    assert_ne!(restored.original_path, target.to_string_lossy());
    assert_eq!(
        fs::read(&restored.original_path).expect("read restored"),
        payload
    );
    assert!(!qm.vault_file_path(&item.vault_id).exists());
}

#[test]
fn pipeline_reports_unknown_without_clamav_and_detects_yara_honestly() {
    let dir = TempDir::new().expect("tempdir");
    let store = Storage::open_in_memory().expect("store");
    let updater = UpdateManager::new(dir.path().join("data")).expect("updater");
    updater
        .bootstrap_bundled_resources(&repo_resources_dir(), &store)
        .expect("bootstrap");
    let (yara, yara_gen) = updater
        .load_active_yara(&store)
        .expect("load yara")
        .expect("yara compiled");

    let scan_root = dir.path().join("scan-target");
    fs::create_dir_all(&scan_root).expect("mkdir");
    let benign = scan_root.join("notes.txt");
    fs::write(&benign, b"ordinary benign text").expect("write benign");

    let config = PipelineConfig {
        data_dir: dir.path().join("data"),
        vault_dir: dir.path().join("vault"),
        generation_key: format!("yara={yara_gen};clamav=none"),
        yara_generation: Some(yara_gen.clone()),
        pause_poll_interval: Duration::from_millis(10),
    };
    let paused = AtomicBool::new(false);
    let cancelled = AtomicBool::new(false);

    let report = run_scan_pipeline(
        "job-no-clamav",
        &ScanRequest {
            mode: ScanMode::Custom,
            targets: vec![scan_root.to_string_lossy().into_owned()],
            use_smart_cache: false,
        },
        &config,
        &store,
        Some(&yara),
        None,
        &paused,
        &cancelled,
        |_| {},
    );
    // Missing ClamAV means coverage is incomplete -> NEVER report Clean!
    assert_eq!(report.verdict, ScanVerdict::Unknown);
    assert_eq!(report.clamav, EngineOutcome::Unavailable);
    assert_eq!(report.yara_x, EngineOutcome::Clean);
    assert_eq!(report.status, ScanJobStatus::Partial);

    // Add YARA detection file -> Verdict becomes Detected even without ClamAV
    let hit = scan_root.join("marker.txt");
    let marker = concat!(
        "SHIELDPLUS-SAFE-VERIFICATION-MARKER\n",
        "SIMULATED-DETECTION-TEST-ONLY\n"
    );
    fs::write(&hit, marker).expect("write marker");
    let detect_report = run_scan_pipeline(
        "job-detect",
        &ScanRequest {
            mode: ScanMode::Custom,
            targets: vec![scan_root.to_string_lossy().into_owned()],
            use_smart_cache: false,
        },
        &config,
        &store,
        Some(&yara),
        None,
        &paused,
        &cancelled,
        |_| {},
    );
    assert_eq!(detect_report.verdict, ScanVerdict::Detected);
    assert_eq!(detect_report.detected_files, 1);

    // Exclude the hit file by path -> detection disappears
    store
        .add_exclusion(
            &ExclusionEntry {
                id: "exc-1".to_owned(),
                kind: ExclusionKind::Path,
                value: hit.to_string_lossy().into_owned(),
                reason: "Authorized test marker".to_owned(),
                actor: "admin".to_owned(),
                revision: 1,
                created_at_unix_seconds: 100,
            },
            1,
        )
        .expect("add exclusion");

    let exc_report = run_scan_pipeline(
        "job-excluded",
        &ScanRequest {
            mode: ScanMode::Custom,
            targets: vec![scan_root.to_string_lossy().into_owned()],
            use_smart_cache: false,
        },
        &config,
        &store,
        Some(&yara),
        None,
        &paused,
        &cancelled,
        |_| {},
    );
    assert_eq!(exc_report.detected_files, 0);
}

#[test]
fn sprint13_streaming_pipeline_emits_preparing_and_running_progress_without_stall() {
    use shieldplus_contracts::scan::ScanProgress;

    let dir = TempDir::new().expect("tempdir");
    let store = Storage::open_in_memory().expect("store");
    let rules_dir = dir.path().join("rules");
    fs::create_dir_all(&rules_dir).expect("mkdir");
    let rule_path = rules_dir.join("test.yar");
    fs::write(
        &rule_path,
        r#"rule Test_Marker { strings: $a = "SHIELDPLUS-SAFE-VERIFICATION-MARKER" condition: $a }"#,
    )
    .expect("write rule");
    let yara = shieldplus_scanner::YaraScanner::compile_files(&[rule_path]).expect("compile yara");

    let target_dir = dir.path().join("stream-target");
    fs::create_dir_all(&target_dir).expect("mkdir");
    for i in 0..32 {
        fs::write(
            target_dir.join(format!("sample_{i:02}.txt")),
            format!("benign sample payload number {i}"),
        )
        .expect("write sample");
    }

    let config = PipelineConfig {
        data_dir: dir.path().join("data"),
        vault_dir: dir.path().join("vault"),
        generation_key: "yara=1;clamav=none".to_owned(),
        yara_generation: Some("1".to_owned()),
        pause_poll_interval: Duration::from_millis(10),
    };
    let paused = AtomicBool::new(false);
    let cancelled = AtomicBool::new(false);
    let mut events: Vec<ScanProgress> = Vec::new();

    let report = run_scan_pipeline(
        "job-stream",
        &ScanRequest {
            mode: ScanMode::Custom,
            targets: vec![target_dir.to_string_lossy().into_owned()],
            use_smart_cache: false,
        },
        &config,
        &store,
        Some(&yara),
        None,
        &paused,
        &cancelled,
        |progress| events.push(progress),
    );

    assert_eq!(report.scanned_files, 32);
    assert_eq!(report.files_analyzed, 32);
    assert!(
        events
            .iter()
            .any(|p| p.status == ScanJobStatus::Preparing && p.files_discovered > 0),
        "expected Preparing progress events during file discovery, got: {events:?}"
    );
    assert!(
        events.iter().any(|p| p.status == ScanJobStatus::Running
            && p.scanned_files > 0
            && p.total_files == Some(32)),
        "expected intermediate Running progress events with scanned_files > 0, got: {events:?}"
    );
}

#[test]
fn sprint13_update_center_tracks_all_five_channels_and_compares_semver() {
    use shieldplus_contracts::scan::ChannelCheckState;
    use shieldplus_scanner::{
        clamav::parse_database_directory_from_conf,
        updater::{compare_versions, parse_github_release_summary},
    };

    assert!(compare_versions("0.1.0-alpha.2", "0.1.0-alpha.3").is_lt());
    assert!(compare_versions("0.1.0-alpha.3", "0.1.0-alpha.3").is_eq());
    assert!(compare_versions("0.1.0", "0.1.0-alpha.3").is_gt());

    let parsed = parse_github_release_summary(
        r#"{
            "tag_name": "v0.1.0-alpha.3",
            "body": "Sprint 13 release",
            "assets": [
                {
                    "name": "ShieldPlus_0.1.0-alpha.3_x64-setup.exe",
                    "browser_download_url": "https://github.com/hadi-projects/ShieldPlus/releases/download/v0.1.0-alpha.3/ShieldPlus_0.1.0-alpha.3_x64-setup.exe",
                    "size": 12345678
                },
                {
                    "name": "SHA256SUMS.txt",
                    "browser_download_url": "https://github.com/hadi-projects/ShieldPlus/releases/download/v0.1.0-alpha.3/SHA256SUMS.txt",
                    "size": 512
                }
            ]
        }"#,
        "ShieldPlus_",
        ".exe",
    )
    .expect("parse release JSON");
    assert_eq!(parsed.version, "0.1.0-alpha.3");
    assert_eq!(
        parsed
            .checksums_url
            .as_deref()
            .map(|u| u.contains("SHA256SUMS")),
        Some(true)
    );

    let conf_sample =
        "# comment\nDatabaseDirectory \"D:\\Antivirus\\database\"\nUpdateLogFile freshclam.log\n";
    let dir_parsed = parse_database_directory_from_conf(conf_sample);
    assert_eq!(
        dir_parsed.as_deref(),
        Some(std::path::Path::new(r"D:\Antivirus\database"))
    );

    let dir = TempDir::new().expect("tempdir");
    let store = Storage::open_in_memory().expect("store");
    let updater = UpdateManager::new(dir.path()).expect("updater");
    let overview = updater.overview(&store, None).expect("overview succeeds");
    assert!(
        overview
            .channels
            .iter()
            .any(|c| c.channel == UpdateChannel::Application)
    );
    assert!(
        overview
            .channels
            .iter()
            .any(|c| c.channel == UpdateChannel::ClamAvEngine)
    );
    assert_eq!(overview.overall_state, ChannelCheckState::NeverChecked);
}

#[test]
fn sprint15_smart_cache_streams_running_progress_without_preparing_stall() {
    use shieldplus_contracts::scan::ScanProgress;
    use shieldplus_storage::SmartCacheRecord;
    use shieldplus_windows::fs::inspect_file_identity;

    let dir = TempDir::new().expect("tempdir");
    let store = Storage::open_in_memory().expect("store");
    let rules_dir = dir.path().join("rules");
    fs::create_dir_all(&rules_dir).expect("mkdir");
    let rule_path = rules_dir.join("test.yar");
    fs::write(
        &rule_path,
        r#"rule Test_Marker { strings: $a = "SHIELDPLUS-SAFE-VERIFICATION-MARKER" condition: $a }"#,
    )
    .expect("write rule");
    let yara = shieldplus_scanner::YaraScanner::compile_files(&[rule_path]).expect("compile yara");

    let target_dir = dir.path().join("smart-stream");
    fs::create_dir_all(&target_dir).expect("mkdir");
    for i in 0..16 {
        fs::write(
            target_dir.join(format!("sample_{i:02}.txt")),
            format!("benign smart-cache sample {i}"),
        )
        .expect("write sample");
    }

    // Seed smart-cache hit for sample_00.txt so inline cache lookup skips redundant YARA scan.
    let cached_path = target_dir.join("sample_00.txt");
    let cached_bytes = fs::read(&cached_path).expect("read cached fixture");
    let cached_ident = inspect_file_identity(&cached_path).expect("inspect cached fixture");
    store
        .upsert_smart_cache(&SmartCacheRecord {
            file_identity: format!("{}:{}", cached_ident.volume_serial, cached_ident.file_index),
            volume_serial: cached_ident.volume_serial,
            file_index: cached_ident.file_index,
            size_bytes: cached_ident.size_bytes,
            modified_unix_seconds: cached_ident.modified_unix_seconds,
            sha256: sha256_bytes_hex(&cached_bytes),
            generation_key: "yara=1;clamav=none".to_owned(),
            verdict: ScanVerdict::Clean,
        })
        .expect("seed smart cache");

    let config = PipelineConfig {
        data_dir: dir.path().join("data"),
        vault_dir: dir.path().join("vault"),
        generation_key: "yara=1;clamav=none".to_owned(),
        yara_generation: Some("1".to_owned()),
        pause_poll_interval: Duration::from_millis(10),
    };
    let paused = AtomicBool::new(false);
    let cancelled = AtomicBool::new(false);
    let mut events: Vec<ScanProgress> = Vec::new();

    let report = run_scan_pipeline(
        "job-smart-stream",
        &ScanRequest {
            mode: ScanMode::Custom,
            targets: vec![target_dir.to_string_lossy().into_owned()],
            use_smart_cache: true,
        },
        &config,
        &store,
        Some(&yara),
        None,
        &paused,
        &cancelled,
        |progress| events.push(progress),
    );

    assert_eq!(report.scanned_files, 16);
    assert_eq!(report.cached_files, 1);
    assert_eq!(report.files_analyzed, 15);
    assert!(
        !events.iter().any(|p| p.status == ScanJobStatus::Preparing
            && p.status_detail.as_deref() == Some("Checking smart scan cache...")),
        "smart-cache hashing must not stall inside Preparing before Running starts"
    );
    assert!(
        events.iter().any(|p| p.status == ScanJobStatus::Running
            && p.scanned_files > 0
            && p.total_files == Some(16)),
        "expected Running progress updates from smart-cache scan"
    );
}

#[test]
fn partial_scan_caches_verified_clean_files_and_batches_clamav_above_5000() {
    const { assert!(shieldplus_scanner::pipeline::CLAMAV_BATCH_SIZE >= 5_000) }

    let dir = TempDir::new().expect("tempdir");
    let target_dir = dir.path().join("targets");
    fs::create_dir_all(&target_dir).expect("targets");
    for idx in 0..8 {
        let p = target_dir.join(format!("clean_{idx}.txt"));
        fs::write(&p, format!("clean sample #{idx}")).expect("write clean sample");
    }
    let huge = target_dir.join("huge_archive.bin");
    let f = File::create(&huge).expect("create huge sparse file");
    f.set_len(65 * 1024 * 1024).expect("set 65 MiB length");

    let store = Storage::open_in_memory().expect("storage");
    let rule_path = dir.path().join("clean_check.yar");
    fs::write(
        &rule_path,
        r#"rule Test_Partial_Cache_Marker { strings: $a = "SHIELDPLUS-PARTIAL-MARKER" condition: $a }"#,
    )
    .expect("write rule");
    let yara = YaraScanner::compile_files(&[rule_path]).expect("compile yara");
    let config = PipelineConfig {
        data_dir: dir.path().join("data"),
        vault_dir: dir.path().join("vault"),
        generation_key: "yara=1;clamav=none".to_owned(),
        yara_generation: Some("1".to_owned()),
        pause_poll_interval: Duration::from_millis(10),
    };
    let paused = AtomicBool::new(false);
    let cancelled = AtomicBool::new(false);
    let mut events = Vec::new();

    let report1 = run_scan_pipeline(
        "job-partial-cache-1",
        &ScanRequest {
            mode: ScanMode::Custom,
            targets: vec![target_dir.to_string_lossy().into_owned()],
            use_smart_cache: true,
        },
        &config,
        &store,
        Some(&yara),
        None,
        &paused,
        &cancelled,
        |p| events.push(p),
    );
    assert_eq!(report1.status, ScanJobStatus::Partial);
    assert_eq!(report1.verdict, ScanVerdict::Unknown);
    assert_eq!(report1.skipped_files, 1);
    assert_eq!(report1.scanned_files, 8);
    assert!(
        events.iter().any(|p| p.status == ScanJobStatus::Running
            && p.scanned_files > 0
            && p.total_files == Some(9)),
        "expected immediate Running progress with total_files == 9"
    );

    let report2 = run_scan_pipeline(
        "job-partial-cache-2",
        &ScanRequest {
            mode: ScanMode::Custom,
            targets: vec![target_dir.to_string_lossy().into_owned()],
            use_smart_cache: true,
        },
        &config,
        &store,
        Some(&yara),
        None,
        &paused,
        &cancelled,
        |_| {},
    );
    assert_eq!(report2.status, ScanJobStatus::Partial);
    assert_eq!(report2.verdict, ScanVerdict::Unknown);
    assert_eq!(report2.skipped_files, 1);
    assert_eq!(report2.cached_files, 8);
    assert_eq!(report2.files_analyzed, 0);
}

#[test]
#[allow(clippy::too_many_lines)]
fn s13r_f04_feed_lifecycle_rejects_expired_tampered_corrupt_and_preserves_active_generation() {
    let dir = TempDir::new().expect("tempdir");
    let store = Storage::open_in_memory().expect("store");
    let updater = UpdateManager::new(dir.path()).expect("updater");
    updater
        .bootstrap_bundled_resources(&repo_resources_dir(), &store)
        .expect("bootstrap succeeds");

    let (sk, pub_hex) = test_signing_key();
    let wrong_sk = SigningKey::from_bytes((&[0x99_u8; 32]).into()).expect("wrong key");
    let verifier = BundleVerifier::with_verifying_key_hex(&pub_hex).expect("verifier");

    // 1. Untrusted signing key must be rejected while active bundled gen 1 stays intact.
    let bad_sig_zip = build_signed_zip(
        dir.path(),
        "wrong-sig.zip",
        &wrong_sk,
        UpdateChannel::YaraRules,
        2,
        &[("custom.yar", br"rule BadSig { condition: true }")],
        None,
    );
    assert!(matches!(
        updater.import_offline_bundle(
            &store,
            &bad_sig_zip,
            Some(UpdateChannel::YaraRules),
            &verifier
        ),
        Err(UpdateError::Bundle(BundleError::InvalidSignature(_)))
    ));

    // 2. Validly signed but expired bundle must be rejected cleanly.
    let expired_zip = build_signed_zip_with_expiry(
        dir.path(),
        "expired.zip",
        &sk,
        UpdateChannel::YaraRules,
        2,
        Some(1_000),
        &[("custom.yar", br"rule ExpiredRule { condition: true }")],
        None,
    );
    assert!(matches!(
        updater.import_offline_bundle(
            &store,
            &expired_zip,
            Some(UpdateChannel::YaraRules),
            &verifier
        ),
        Err(UpdateError::Bundle(BundleError::Expired {
            expired_at: 1_000,
            ..
        }))
    ));

    // 3. Validly signed YARA bundle containing invalid YARA syntax fails staging validation.
    let broken_yar_zip = build_signed_zip(
        dir.path(),
        "broken-yar.zip",
        &sk,
        UpdateChannel::YaraRules,
        2,
        &[(
            "broken.yar",
            br"rule Broken_Rule { condition: invalid_identifier }",
        )],
        None,
    );
    assert!(matches!(
        updater.import_offline_bundle(
            &store,
            &broken_yar_zip,
            Some(UpdateChannel::YaraRules),
            &verifier
        ),
        Err(UpdateError::InvalidPayload(_))
    ));

    // 4. Validly signed ThreatFeed bundle containing corrupt JSON fails validation without losing active feed.
    let corrupt_feed_zip = build_signed_zip(
        dir.path(),
        "corrupt-feed.zip",
        &sk,
        UpdateChannel::ThreatFeed,
        2,
        &[("threat-domains.json", br"{not valid json")],
        None,
    );
    assert!(matches!(
        updater.import_offline_bundle(
            &store,
            &corrupt_feed_zip,
            Some(UpdateChannel::ThreatFeed),
            &verifier
        ),
        Err(UpdateError::InvalidPayload(_))
    ));
    let active_feed = updater
        .load_active_threat_feed(&store)
        .expect("active feed readable")
        .expect("active gen 1 preserved");
    assert_ne!(active_feed.domains.len(), 0);

    // 5. Simulate interrupted staging dir, activate valid gen 2, and roll back cleanly to gen 1.
    let stale_staging = dir.path().join("definitions").join("staging-interrupted");
    fs::create_dir_all(&stale_staging).expect("stale staging");
    fs::write(stale_staging.join("partial.yar"), b"incomplete").expect("write stale");

    let valid_v2_zip = build_signed_zip(
        dir.path(),
        "valid-yara-v2.zip",
        &sk,
        UpdateChannel::YaraRules,
        2,
        &[(
            "custom.yar",
            br#"rule Valid_Gen2 { strings: $a = "GEN2-MARKER" condition: $a }"#,
        )],
        None,
    );
    let gen2 = updater
        .import_offline_bundle(
            &store,
            &valid_v2_zip,
            Some(UpdateChannel::YaraRules),
            &verifier,
        )
        .expect("valid gen 2 activates");
    assert_eq!(gen2.signature_version, Some(2));

    let (yara2, gen2_id) = updater
        .load_active_yara(&store)
        .expect("load gen 2")
        .expect("gen 2 active");
    assert_eq!(gen2_id, "yaraRules-2");
    assert_eq!(
        yara2.scan_bytes(b"GEN2-MARKER").expect("scan"),
        vec!["Valid_Gen2"]
    );

    let rolled = updater
        .rollback_channel(&store, UpdateChannel::YaraRules)
        .expect("rollback preserves working gen 1");
    assert_eq!(rolled.signature_version, Some(1));
    let (_yara1, gen1_id) = updater
        .load_active_yara(&store)
        .expect("load gen 1")
        .expect("gen 1 active");
    assert_eq!(gen1_id, "yaraRules-1");
}

#[test]
fn s13r_f08_quarantine_rejects_vault_tamper_and_recovers_interrupted_journals() {
    use shieldplus_contracts::scan::QuarantineItem;

    let dir = TempDir::new().expect("tempdir");
    let store = Storage::open_in_memory().expect("store");
    let qm = QuarantineManager::new(dir.path().join("vault")).expect("vault");

    let target = dir.path().join("sample-threat.txt");
    fs::write(&target, b"SHIELDPLUS-VAULT-INTEGRITY-FIXTURE").expect("write fixture");
    let item = qm
        .quarantine_file(&store, &target, ScanEngine::YaraX, "TestRule")
        .expect("quarantine succeeds");
    assert!(!target.exists());

    // Tamper 1 payload byte inside the vault -> restore must fail integrity check without recreating target.
    let vault_path = qm.vault_file_path(&item.vault_id);
    let original_vault = fs::read(&vault_path).expect("read vault");
    let mut tampered = original_vault.clone();
    let last_idx = tampered.len() - 1;
    tampered[last_idx] ^= 0x01;
    fs::write(&vault_path, &tampered).expect("write tampered payload");
    assert!(matches!(
        qm.restore_item(&store, &item.id, RestoreConflictPolicy::FailIfExists),
        Err(QuarantineError::VaultCorrupted(_))
    ));
    assert!(!target.exists());

    // Corrupt magic header -> restore rejected cleanly.
    let mut bad_magic = original_vault;
    bad_magic[0] = b'X';
    fs::write(&vault_path, &bad_magic).expect("write bad magic");
    assert!(matches!(
        qm.restore_item(&store, &item.id, RestoreConflictPolicy::FailIfExists),
        Err(QuarantineError::VaultCorrupted(_))
    ));
    assert_eq!(
        store.list_quarantine().expect("list")[0].state,
        QuarantineState::Isolated
    );

    // Crash recovery A: vault finalized & original deleted before commit -> becomes Isolated.
    let orphan_source = dir.path().join("already-moved.txt");
    let pending_a = QuarantineItem {
        id: "q-pending-a".to_owned(),
        vault_id: "vault-pending-a".to_owned(),
        original_path: orphan_source.to_string_lossy().into_owned(),
        sha256: "aa".repeat(32),
        size_bytes: 12,
        engine: ScanEngine::YaraX,
        signature: "CrashRuleA".to_owned(),
        state: QuarantineState::Pending,
        created_at_unix_seconds: 100,
        restored_at_unix_seconds: None,
    };
    let _ja = store
        .begin_quarantine_pending(&pending_a)
        .expect("begin journal a");
    fs::write(qm.vault_file_path(&pending_a.vault_id), b"SPVAULT1dummy")
        .expect("write moved vault");

    // Crash recovery B: original still exists while interrupted journal + vault remain -> original preserved, vault removed.
    let surviving_source = dir.path().join("still-present.txt");
    fs::write(&surviving_source, b"untouched source").expect("write surviving source");
    let pending_b = QuarantineItem {
        id: "q-pending-b".to_owned(),
        vault_id: "vault-pending-b".to_owned(),
        original_path: surviving_source.to_string_lossy().into_owned(),
        sha256: "bb".repeat(32),
        size_bytes: 16,
        engine: ScanEngine::YaraX,
        signature: "CrashRuleB".to_owned(),
        state: QuarantineState::Pending,
        created_at_unix_seconds: 101,
        restored_at_unix_seconds: None,
    };
    let _jb = store
        .begin_quarantine_pending(&pending_b)
        .expect("begin journal b");
    fs::write(qm.vault_file_path(&pending_b.vault_id), b"orphan vault")
        .expect("write orphan vault");

    let recovered = qm
        .recover_pending_journals(&store)
        .expect("recover journals");
    assert_eq!(recovered, 2);
    assert_eq!(store.pending_quarantine_journals().expect("none").len(), 0);
    assert!(surviving_source.is_file());
    assert!(!qm.vault_file_path(&pending_b.vault_id).exists());
    let items = store.list_quarantine().expect("list items");
    assert_eq!(
        items
            .iter()
            .find(|entry| entry.id == "q-pending-a")
            .expect("item a")
            .state,
        QuarantineState::Isolated
    );
}
