# Backend implementation

## Implemented

- `shieldplus-contracts` defines typed runtime, scan progress/report/finding/issue, and API-error contracts. Verdict aggregation never returns `Clean` when either engine is incomplete/stale or any files were skipped/errored; a detection remains `Detected` even with incomplete coverage.
- `shieldplus-scanner` pins YARA-X 1.25.0. Its in-memory rule compile/scan API is exercised by a deterministic benign test rule; no production rule bundle or app call path exists.
- ClamAV adapter launches an absolute executable with an argument vector, read-only scan flags, symlink following disabled, bounded output/issues/findings, progress parsing, cancellation, scan timeout, version-probe timeout, and signature-age reporting. Debug builds can select executable/database paths from environment; release builds return no configured engine.
- Quick Scan target planning includes Downloads, Desktop, TEMP, current-user Startup, and ProgramData Startup. Unset/non-absolute roots produce issues instead of silently disappearing.
- Tauri app state permits one scan at a time and keeps only the latest report in memory. Blocking scanner work runs via `spawn_blocking`; progress is sent over a Tauri Channel.

## Not implemented / not verified

- SQLite schema/migration, durable scan history, settings/events, restart recovery.
- Windows Security Service, authenticated named pipe, isolated worker process, background execution, tray or notifications.
- FreshClam updater, verified YARA rule generation, signature staging/rollback, packaged ClamAV engine configuration.
- Full/custom scans, picker, quarantine, restore, deletion, exclusions.
- End-to-end cancellation after the latest scanner changes, engine error recovery matrix, malicious/known detection fixture in an authorized VM, and native automation.

Release executable compilation does not prove production scanner readiness. The current app has no configured release engine and cannot report complete protection.
