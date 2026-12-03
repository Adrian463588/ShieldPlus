# PRD — Sprint 13: Functional Repair, Reliability, Native Windows Validation & Release

Status: Active (`E15-F01` .. `E15-F06`) · Spec delta: [`openspec/changes/sprint-13-functional-reliability-release`](../../../openspec/changes/sprint-13-functional-reliability-release/proposal.md).

## Feature Scope

| ID | Feature | Key Acceptance Criteria |
|---|---|---|
| `E15-F01` | Live Scan Lifecycle & Progress Telemetry | Eliminate pre-hash silent stall; stream `Preparing` -> `Running` -> terminal states (`Completed`, `Partial`/`Completed with warnings`, `Cancelled`, `Failed`); zero hardcoded percentage; live counters, current path, elapsed time, and ETA when denominator known |
| `E15-F02` | Bounded Multi-Scan Job Management, Pickers & Quarantine | Bounded worker pool (`2` active workers + queued overflow), duplicate prevention, per-job Pause/Resume/Cancel, Full Scan drive selector, native Win32 file/folder picker, `quarantined_files` & `failed_quarantines` persisted in `ScanReport`, and browsable Scan History |
| `E15-F03` | Unified 5-Channel Update Center & App Updater | Independent status & upstream checks for `ShieldPlus application`, `ClamAV engine`, `Virus definitions` (FreshClam + `freshclam.conf` discovery), `YARA rules` (`YARA-X` version shown distinctly), and `Threat intelligence`; SHA-256 / ECDSA verification; offline & check-failure truthfulness; confirmed installer launch |
| `E15-F04` | Actionable Category Cleanup | `Analyze -> Select categories (Temporary files, Browser cache, Crash reports, Recycle Bin) -> Clean <total> -> Confirm -> Cleaning progress -> Results + Analyze again`; locked/skipped/duration counters; Activity logging; TOCTOU-hardened deletion preserved |
| `E15-F05` | Clean Crayon v2 UI Polish & Native Windows QA | Proportional cards, accessible `<dialog>` confirmations, reduced-motion indeterminate bar, Light/Dark & `1024x640`/`1366x768`/`1920x1080` checks, removal of raw enum IDs and developer jargon |
| `E15-F06` | Signed-Check Windows Release (`v0.1.0-alpha.3`) | Verified NSIS setup `.exe`, ready-to-use portable `.zip`, `SHA256SUMS.txt`, SPDX SBOM, `README.md` top download links, and GitHub Release `v0.1.0-alpha.3` |
