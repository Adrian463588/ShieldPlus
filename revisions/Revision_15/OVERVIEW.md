# Revision 15 — Sprint 13 Overview (Functional Repair, Reliability & Release)

## Scope & Feature IDs
- **OpenSpec Delta**: [sprint-13-functional-reliability-release](../../openspec/changes/sprint-13-functional-reliability-release/proposal.md)
- **Sprint PRD**: [PRD_SPRINT_13.md](../../docs/sprints/Sprint_13/PRD_SPRINT_13.md)
- **Baseline**: `main` @ `402a0bf` (`v0.1.0-alpha.2`)
- **Feature IDs**: `E15-F01`, `E15-F02`, `E15-F03`, `E15-F04`, `E15-F05`, `E15-F06` (`BUG-001`–`BUG-010`)
- **Target Version**: `0.1.0-alpha.3` (`v0.1.0-alpha.3`)

## Summary of Changes
1. **Scanning & Multi-Job Execution (`E15-F01`, `E15-F02`)**:
   - Eliminated blocking double-read pre-hash stall in `crates/shieldplus-scanner/src/pipeline.rs`; added throttled `ScanJobStatus::Preparing` discovery updates, single-pass SHA-256 calculation during `run_yara_phase`, chunked `run_clamav_phase` with `freshclam.conf` / `%PATH%` DB discovery (`clamav.rs`), and accurate `files_discovered` / `files_analyzed` / `started_at_unix_seconds` progress fields.
   - Replaced single `active_scan` mutex slot in `shieldplus-service` (`state.rs`) with bounded `active_scans: Vec<ActiveScanHandle>` (max 3 non-duplicate concurrent jobs), added `GetActiveScans` and `ListScanDrives` IPC ops, moved `auto_quarantine_findings` before `save_scan_report`, and persisted accurate `quarantined_files` & `failed_quarantines` counts.
   - Replaced blocking `start_scan` wait in desktop `backend.rs` with non-blocking `start_scan_job` + background channel streamer + `shieldplus://scan-finished` events and native Win32 `IFileOpenDialog` file/folder/archive pickers (`pick_scan_targets`, `pick_offline_bundle`).
2. **5-Channel Update Center (`E15-F03`)**:
   - Added SQLite schema v4 (`update_channel_state`) in `crates/shieldplus-storage/src/schema.rs` and `UpdateChannel::ClamAvEngine` + `ChannelCheckState` contracts.
   - Added OS-TLS `WinHTTP` client (`crates/shieldplus-windows/src/http.rs`) restricted strictly to GitHub allowlisted HTTPS hosts with redirect re-validation, `CheckUpdates` / `RunAllUpdates` / `InstallAppUpdate` operations, semver comparison (`compare_versions`), FreshClam delta reporting, and SHA-256 verification against `SHA256SUMS.txt` before interactive desktop launch.
3. **Actionable Cleanup & Clean Crayon v2 UI (`E15-F04`, `E15-F05`)**:
   - Replaced `"Preview cleanup"` framing in `UtilitiesView.tsx` with `Analyze system` -> category checklist -> `<dialog>` confirmation -> verified `Cleanup completed` results.
   - Replaced static `35%` bar in `ScanView.tsx` with indeterminate animation (`@media (prefers-reduced-motion: reduce)` compliant), 3 equal-height scan mode cards, live multi-job tracking cards + elapsed/ETA, Scan History table, and structured 5-channel Update Center UI with EN/ID & Light/Dark support.
