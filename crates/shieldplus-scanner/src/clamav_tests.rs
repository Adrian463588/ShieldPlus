use std::{
    io::Cursor,
    process::{Command, Stdio},
    sync::atomic::AtomicBool,
    time::{Duration, UNIX_EPOCH},
};

use shieldplus_contracts::scan::{ScanIssue, ScanIssueKind};

use crate::clamav::{
    ClamAvLine, ClamAvProgress, ScanMetrics, capture_stderr, consume_line, is_signature_fresh,
    parse_clamav_version, parse_scan_line, run_scan_process,
};

#[test]
fn parses_clamav_version_and_database_build_time() {
    let info = parse_clamav_version("ClamAV 1.5.3/28096/Tue Aug 18 13:27:40 2026\n")
        .expect("supported ClamAV version output");

    assert_eq!(info.engine_version, "1.5.3");
    assert_eq!(info.database_version, 28096);
    assert_eq!(
        info.database_built_at,
        UNIX_EPOCH + Duration::from_secs(1_787_059_660)
    );
}

#[test]
fn rejects_unparseable_or_future_signature_dates_as_fresh() {
    assert!(parse_clamav_version("ClamAV unknown").is_none());
    assert!(parse_clamav_version("ClamAV 1.5.3/28096/Tue Feb 31 13:27:40 2026").is_none());
    let built_at = UNIX_EPOCH + Duration::from_hours(500_000);
    let now = UNIX_EPOCH + Duration::from_secs(1_799_999_999);
    assert!(!is_signature_fresh(built_at, now, Duration::from_secs(60)));
}

#[test]
fn signature_freshness_uses_an_inclusive_age_limit() {
    let now = UNIX_EPOCH + Duration::from_secs(2_000_000_000);
    let built_at = now - Duration::from_hours(168);
    assert!(is_signature_fresh(built_at, now, Duration::from_hours(168)));
}

#[test]
fn parses_scan_results_without_misreading_windows_drive_colons() {
    assert_eq!(
        parse_scan_line(r"C:\Users\A & B\Downloads\sample.txt: Win.Test.Signature FOUND"),
        ClamAvLine::Detection {
            path: r"C:\Users\A & B\Downloads\sample.txt".to_owned(),
            signature: "Win.Test.Signature".to_owned(),
        }
    );
    assert_eq!(
        parse_scan_line(r"D:\scan\sample.txt: OK"),
        ClamAvLine::Scanned(r"D:\scan\sample.txt".to_owned())
    );
}

#[test]
fn treats_size_limit_and_access_errors_as_incomplete_coverage() {
    assert!(matches!(
        parse_scan_line(r"C:\large.bin: Heuristics.Limits.Exceeded FOUND"),
        ClamAvLine::Skipped { .. }
    ));
    assert!(matches!(
        parse_scan_line(r"C:\locked.bin: Can't open file ERROR"),
        ClamAvLine::Error { .. }
    ));
}

#[test]
fn global_clamav_diagnostics_mark_coverage_incomplete() {
    let mut metrics = ScanMetrics::default();
    let mut progress = |_: ClamAvProgress| {};

    consume_line(
        "ERROR: unable to read ClamAV output",
        &mut metrics,
        &mut progress,
    );
    consume_line(
        "WARNING: a scan limit was exceeded",
        &mut metrics,
        &mut progress,
    );

    assert_eq!(metrics.error_files, 1);
    assert_eq!(metrics.skipped_files, 1);
    assert_eq!(metrics.issues.len(), 2);
    assert!(metrics.issues.iter().all(|issue| issue.path.is_none()));
}

#[test]
fn specific_clamav_limit_alert_is_skipped_not_malware() {
    let mut metrics = ScanMetrics::default();
    let mut progress = |_: ClamAvProgress| {};

    consume_line(
        r"C:\archive.zip: Heuristics.Limits.Exceeded.MaxFiles FOUND",
        &mut metrics,
        &mut progress,
    );

    assert_eq!(metrics.skipped_files, 1);
    assert_eq!(metrics.detected_files, 0);
    assert_eq!(metrics.issues[0].kind, ScanIssueKind::Skipped);
}

#[test]
fn retains_path_and_reason_for_skipped_and_inaccessible_files() {
    let mut metrics = ScanMetrics::default();
    let mut progress = |_: ClamAvProgress| {};

    consume_line(
        r"C:\locked.bin: Can't open file ERROR",
        &mut metrics,
        &mut progress,
    );

    assert_eq!(metrics.error_files, 1);
    assert_eq!(
        metrics.issues,
        vec![ScanIssue {
            kind: ScanIssueKind::Error,
            path: Some(r"C:\locked.bin".to_owned()),
            reason: "Can't open file ERROR".to_owned(),
        }]
    );
}

#[test]
fn captures_a_bounded_human_readable_stderr_summary() {
    let output = capture_stderr(Cursor::new(b"first line\r\nsecond line\n"));

    assert_eq!(output, "first line second line");

    let oversized = capture_stderr(Cursor::new(vec![b'x'; 8_192]));
    assert!(oversized.len() <= 512);
}

#[test]
fn run_scan_process_emits_keepalive_heartbeat_while_waiting_for_stdout() {
    #[cfg(windows)]
    let mut child = Command::new("cmd")
        .args(["/C", "ping -n 3 127.0.0.1 >nul"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn silent child");
    #[cfg(not(windows))]
    let mut child = Command::new("sh")
        .args(["-c", "sleep 1.2"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn silent child");

    let cancelled = AtomicBool::new(false);
    let mut metrics = ScanMetrics::default();
    let mut ticks = 0usize;
    let (_term, _status, _err) = run_scan_process(
        &mut child,
        Duration::from_secs(10),
        &cancelled,
        &mut metrics,
        &mut |prog| {
            assert_eq!(prog.scanned_files, 0);
            ticks += 1;
        },
    )
    .expect("wait silent process cleanly");

    assert!(
        ticks >= 1,
        "expected keepalive progress heartbeat while ClamAV process loads database silently"
    );
}
