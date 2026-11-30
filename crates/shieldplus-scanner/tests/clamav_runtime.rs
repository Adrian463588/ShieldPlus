use std::{path::PathBuf, sync::atomic::AtomicBool};

use shieldplus_contracts::scan::EngineOutcome;
use shieldplus_scanner::clamav::{ClamAvScanner, ScanTermination};

#[test]
#[ignore = "requires a locally installed ClamAV and explicitly configured signature database"]
fn scans_a_benign_fixture_with_measured_file_progress() {
    let scanner = ClamAvScanner::from_environment()
        .expect("configured ClamAV paths must be valid")
        .expect("set the ClamAV paths for this isolated runtime check");
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("revisions/Revision_04/evidence/fixtures/benign-file.txt");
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
