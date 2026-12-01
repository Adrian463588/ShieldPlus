use std::{
    fs::OpenOptions,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

use shieldplus_contracts::scan::EngineOutcome;
use shieldplus_scanner::clamav::{ClamAvScanner, ScanTermination};

fn configured_scanner() -> ClamAvScanner {
    ClamAvScanner::from_environment()
        .expect("configured ClamAV paths must be valid")
        .expect("set the ClamAV paths for this isolated runtime check")
}

fn benign_fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("revisions/Revision_04/evidence/fixtures/benign-file.txt")
}

#[test]
#[ignore = "requires a locally installed ClamAV and explicitly configured signature database"]
fn scans_a_benign_fixture_with_measured_file_progress() {
    let scanner = configured_scanner();
    let fixture = benign_fixture();
    let cancelled = AtomicBool::new(false);
    let mut progress = Vec::new();
    let summary = scanner
        .scan_paths(&[fixture], &cancelled, |item| progress.push(item))
        .expect("ClamAV should scan the benign fixture");

    assert_eq!(summary.termination, ScanTermination::Completed);
    assert_eq!(summary.scanned_files, 1);
    assert_eq!(summary.detected_files, 0);
    assert_eq!((summary.skipped_files, summary.error_files), (0, 0));
    assert!(
        !progress.is_empty(),
        "scanner must report actual file progress"
    );
    assert_eq!(
        summary.outcome,
        if summary.signature_fresh {
            EngineOutcome::Clean
        } else {
            EngineOutcome::Stale
        }
    );
}

#[test]
#[ignore = "requires a locally installed ClamAV and explicitly configured signature database"]
fn oversized_benign_file_is_not_reported_as_malware_or_clean() {
    let scanner = configured_scanner();
    let fixture = std::env::temp_dir().join(format!(
        "shieldplus-clamav-limit-{}.bin",
        std::process::id()
    ));
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&fixture)
        .expect("create a new temporary benign fixture");
    file.set_len(110 * 1024 * 1024)
        .expect("size the temporary fixture above ClamAV's default 100 MB limit");
    drop(file);

    let result = scanner.scan_paths(
        std::slice::from_ref(&fixture),
        &AtomicBool::new(false),
        |_| {},
    );
    std::fs::remove_file(&fixture).expect("remove the temporary fixture");
    let summary = result.expect("ClamAV should return an incomplete-coverage report");

    assert_eq!(summary.detected_files, 0);
    assert!(summary.skipped_files > 0);
    assert_ne!(summary.outcome, EngineOutcome::Clean);
}

#[test]
#[ignore = "requires a locally installed ClamAV and explicitly configured signature database"]
fn cancellation_during_signature_loading_stops_the_scan() {
    let scanner = configured_scanner();
    let cancelled = AtomicBool::new(false);
    let summary = thread::scope(|scope| {
        scope.spawn(|| {
            thread::sleep(Duration::from_millis(200));
            cancelled.store(true, Ordering::Relaxed);
        });
        scanner.scan_paths(&[benign_fixture()], &cancelled, |_| {})
    })
    .expect("cancelling the ClamAV process should return a terminal report");

    assert_eq!(summary.termination, ScanTermination::Cancelled);
    assert_ne!(summary.outcome, EngineOutcome::Clean);
}

#[test]
#[ignore = "requires a locally installed ClamAV and explicitly configured signature database"]
fn a_missing_target_preserves_the_successful_file_count_but_prevents_clean() {
    let scanner = configured_scanner();
    let fixture = benign_fixture();
    let missing = fixture.join("cannot-exist-under-a-file");
    let summary = scanner
        .scan_paths(&[fixture, missing], &AtomicBool::new(false), |_| {})
        .expect("the scanner should report successful and inaccessible targets");

    assert_eq!(summary.scanned_files, 1);
    assert_eq!(summary.error_files, 1);
    assert_eq!(summary.outcome, EngineOutcome::Error);
}
