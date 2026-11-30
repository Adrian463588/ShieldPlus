# Backend implementation

## Implemented

`ScanHistoryStore` in the Tauri process opens the app-data SQLite database, enables foreign keys, applies schema version 1 transactionally, and uses a bounded 5-second SQLite busy timeout. A completed report, its detections, and non-detection issues are committed in one transaction. Reports larger than 8 MiB, running reports, and findings inconsistent with the report verdict are rejected.

Quick Scan now uses UUID job identifiers so IDs do not collide after process restart. The backend tags generated findings with `ClamAv`. It persists before returning a successful terminal result. If persistence fails, the IPC call returns an error and the UI does not receive a success result.

If app-data path discovery, directory creation, or database initialization fails, Tauri setup no longer propagates that storage error. History reads and Quick Scan return a storage error; Quick Scan refuses to begin without writable report storage. Native window startup in this degraded condition was not exercised.

## Not implemented by this slice

- Windows Security Service, authenticated named pipe, authorization, service lifecycle, background jobs, or service-owned database writes.
- YARA-X runtime scanning or reviewed production rule generation.
- Full, custom, scheduled, continuous, USB, or multi-engine scan execution.
- Quarantine, restore, deletion, exclusions, report retention, or full scan history UI.
- Packaging ClamAV or its signature database.

This slice must move behind the service writer boundary before Sprint 1 acceptance. See the root [architecture](../../docs/ARCHITECTURE.md) and [OpenSpec design](../../openspec/changes/sprint-1-scan-integration/design.md).
