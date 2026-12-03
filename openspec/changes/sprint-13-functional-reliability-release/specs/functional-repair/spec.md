# OpenSpec Delta: Functional Repair (`sprint-13-functional-reliability-release`)

## Requirements (`E15-F01` .. `E15-F06`)

### E15-F01 — Streaming Scan Progress & Honest Telemetry
- **Given** a connected protection service and a target folder with files
- **When** a scan is started (`Quick`, `Full`, `Custom`, or `Smart`)
- **Then** progress updates stream from `Preparing` (`files_discovered`, `total_files: None`, indeterminate bar) to `Running` (`total_files: Some(n)`, non-zero advancing `scanned_files`), and the UI never renders a hardcoded percentage without a positive `total_files`.

### E15-F02 — Bounded Concurrent Scan Management & Pickers
- **Given** an active Quick Scan running on the backend
- **When** the user selects Drive `D:` (or another non-identical target) and launches Full Scan
- **Then** both jobs run and report independent progress, pause/resume, cancellation, quarantine counts, and persisted history up to the bounded worker limit (`2`), while an identical active request is rejected cleanly (`Conflict`).

### E15-F03 — Multi-Channel Update Center & Verified App Updater
- **Given** the Update Center in Scan / Updates
- **When** the user clicks **Check for updates**
- **Then** ShieldPlus probes local engines (`ClamAV`, `YARA-X`, rule/feed generations, installed app version) and checks approved HTTPS metadata (`GitHub Releases`) cleanly: displaying `"You're up to date"` only when upstream verification succeeds and matches, `"Update available"` when newer verified artifacts exist, and `"Offline"` or `"Check failed"` when network/verification fails — while running FreshClam updates, signed offline ZIP imports, and SHA-256 verified app installer launches safely.

### E15-F04 — Category-Driven Disk Cleanup Workflow
- **Given** Utilities > Cleanup
- **When** the user analyzes storage, selects safe categories (Temporary files, Browser cache, Crash reports, Recycle Bin), confirms deletion, and waits for completion
- **Then** authorized handle-verified files and/or Recycle Bin items are deleted, locked/skipped/reclaimed bytes are reported truthfully, Activity history records the operation, and re-analysis shows zero stale bytes for cleaned fixtures.

### E15-F05 — Clean Crayon v2 UI Polish & Native Windows Testing
- **Then** Scan, Update Center, and Cleanup remove developer jargon and raw enum identifiers, maintain light/dark contrast and keyboard accessibility across `1024x640`, `1366x768`, and `1920x1080`, and pass Rust unit/integration + frontend Vitest/Playwright + Windows SCM/installer gates.

### E15-F06 — Windows EXE & Portable Bundle Release (`v0.1.0-alpha.3`)
- **Then** `v0.1.0-alpha.3` NSIS setup `.exe`, ready-to-use portable `.zip`, checksums, and SPDX SBOM are built cleanly, merged to `main`, tagged, published on GitHub Releases, and linked at the top of `README.md` and release notes.
