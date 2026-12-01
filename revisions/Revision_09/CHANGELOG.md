# Changelog

- Added typed `ScanHistoryEntry` and `ScanHistoryPage` contracts.
- Added metadata-only SQLite pagination (25 entries, newest first, page bound 10,000) and saved report lookup by ID.
- Registered `get_scan_history` and `get_scan_report` Tauri commands.
- Connected Activity History to persisted Quick Scan reports with loading, empty, error, detail, browser-preview, and pagination states.
- Decoupled runtime-health hydration from latest-history hydration.
- Updated OpenSpec requirements, canonical IPC documentation, feature traceability, design evidence, and the README's current acceptance link/capability wording.
- No schema migration and no dependency changes.
