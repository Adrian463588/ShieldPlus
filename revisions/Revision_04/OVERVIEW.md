# Revision 04 — Sprint 1 local scan integration

- Date: 2026-12-01 (Asia/Jakarta)
- Baseline commit: UNKNOWN; repository has no `.git` metadata or history.
- Status: **Sprint 1 NOT ACCEPTED**. One unprivileged Quick Scan vertical slice runs on Windows; core acceptance requirements remain incomplete.
- Scope: E00-F02 dashboard health, E01-F01 Quick Scan, E01-F05 multi-engine verdict boundary, and E01-F06 scan progress/report boundary.
- Product authority: root `docs/PRD.md`; this revision records code, test evidence, blockers, and handoff without copying or changing the requirement baseline.

## Implemented slice

- Rust workspace contains typed scan/runtime contracts, a ClamAV process adapter, and a YARA-X 1.25.0 compile/scan module with a benign test rule.
- Tauri exposes `get_runtime_status`, `get_last_scan`, `start_quick_scan` with a progress channel, and `cancel_scan`.
- Quick Scan selects Downloads, Desktop, TEMP, current-user Startup, and ProgramData Startup; non-absolute or absent roots become explicit issues.
- Native Windows run scanned 8 fixture files with 0 detections, 0 skipped, and 0 file errors. This was a development-configured ClamAV run with stale definitions and no active production YARA-X rules. The terminal verdict was `Unknown` / `Partial`; see `evidence/test-results/native-ui-run.md`.
- Results and active-scan state live only in the desktop process. There is no durable history or service-backed background execution.

## Acceptance blockers

SQLite persistence, production YARA-X rule provenance/loading, FreshClam and rule updates, full/custom scans, quarantine/restore/delete, exclusions, Windows Security Service, authenticated desktop-to-service IPC, restart recovery, tray, native automation, installer/uninstaller, and complete performance/license/security audits are not implemented or verified. Release builds intentionally do not select an engine through environment variables; the release build compiles, but the app has no packaged ClamAV engine configuration.

## Security boundary

The slice is read-only and unprivileged. It does not disable or alter Defender, Windows Firewall, Secure Boot, HVCI, UAC, or system policy. The current Tauri commands are app-local IPC and do not implement the target authenticated Windows Service named pipe. No current result can be called clean without fresh signatures, active verified YARA-X rules, and complete coverage.
