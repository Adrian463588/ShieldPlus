# Revision 15 — Sprint 13 Initial Audit & Root Cause Analysis

Baseline: `main` @ `402a0bf` (`v0.1.0-alpha.2`), inspected `2026-12-03` on Windows 11 x64.

## Tooling & Host Environment Verified
- `specify.exe` (`Spec Kit` `1.65.2`), `rustup` / `cargo` (`1.100.0`), `node` (`24.11.0`), `npx playwright`, `gh`.
- Installed on host: `C:\Program Files\ClamAV\clamscan.exe`, `freshclam.exe`, `clamdscan.exe`; database & `freshclam.conf` observed under `D:\Antivirus\`.

## Bug Traceability & Root Causes (`BUG-001` .. `BUG-010`)

| ID | Observed Symptom | Verified Code Root Cause | Target Crate / File |
|---|---|---|---|
| BUG-001 | Scan stuck on `Queued` with `0 checked` | `collect_candidate_paths` walks all directories silently without emitting `Preparing` updates, then `run_scan_pipeline` sequentially SHA-256 hashes every uncached file (`<= 64 MiB`) emitting progress only on cache hits | `crates/shieldplus-scanner/src/pipeline.rs` |
| BUG-002 | Blue progress bar stuck ~35% with `0` counters | `ScanView.tsx:140-143` hardcodes `: 35` whenever `totalFiles` is `null`/`0`; no indeterminate bar or elapsed/ETA calculation | `apps/desktop/src/views/ScanView.tsx` |
| BUG-003 | Cannot run Quick + Full scan simultaneously | `ServiceContext.active_scan` (`Option<ActiveScanHandle>`) rejects any 2nd scan; `App.tsx` tracks single `scanPending: boolean` and disables launch button | `crates/shieldplus-service/src/state.rs`, `apps/desktop/src/App.tsx` |
| BUG-004 | Missing quarantine count, drive choice, custom picker, history | `auto_quarantine_findings` runs after `save_scan_report`; no `quarantined_files`/`failed_quarantines` fields; no `ListScanDrives`, no native file/folder dialog, single-report display only | `crates/shieldplus-contracts/src/scan.rs`, `crates/shieldplus-windows/src/fs.rs`, `ScanView.tsx` |
| BUG-005 | Update UI only shows raw `threatFeed`/`yaraRules`; ClamAV hidden | `discover_clamav_database` ignores `freshclam.conf` / `%PATH%`, `freshclam_available` fails discovery, `UpdateStatusOverview` lacks per-channel check results & `ClamAvEngine` | `crates/shieldplus-scanner/src/{clamav,updater}.rs` |
| BUG-006 | No app updater or `"You're up to date"` confirmation | `reqwest` in `src-tauri` lacks TLS (`default-features = false`); no GitHub Releases upstream version check, SHA-256 download verification, or installer confirmation flow | `crates/shieldplus-windows/src/http.rs`, `crates/shieldplus-scanner/src/updater.rs` |
| BUG-007 | Cleanup UX centers on `"Preview cleanup"` and developer paths | `UtilitiesView.tsx:163-270` exposes preview-first copy, separate Recycle Bin flow, and raw local folder paths instead of unified `Analyze -> Select -> Clean -> Confirm -> Results` | `apps/desktop/src/views/UtilitiesView.tsx`, `crates/shieldplus-service/src/handlers/utilities_ops.rs` |
| BUG-008 | Raw channel names & sparse scan feedback | Enum strings (`threatFeed`, `yaraRules`), stretched inputs, missing confirmation/progress micro-states | `apps/desktop/src/views/{ScanView,UtilitiesView}.tsx`, `styles.css` |
| BUG-009 | Sprint 13 end-to-end native Windows & Playwright evidence needed | No multi-scan concurrency, updater rejection/check, or Sprint 13 Playwright regression suite yet | Service, scanner, windows tests + Playwright UI checks |
| BUG-010 | Distribution EXE / README / Release notes update needed | Release bundle `v0.1.0-alpha.3` after Sprint 13 repairs must pass CI and sit at top of `README.md` & Release page | `.github/workflows/{ci,release}.yml`, `README.md` |
