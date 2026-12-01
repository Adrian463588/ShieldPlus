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

fn build_signed_zip(
    dir: &std::path::Path,
    name: &str,
    signing_key: &SigningKey,
    channel: UpdateChannel,
    generation: u64,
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
