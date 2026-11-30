# Revision 04 changelog

- Added typed scan/runtime contracts and fail-closed verdict aggregation.
- Added pinned YARA-X 1.25.0 scanner module and deterministic benign-rule test; no production rule bundle is configured.
- Added bounded ClamAV process adapter with version/freshness probe, target validation, timeout, cancellation, output parsing, capped diagnostics, and issue reporting.
- Added Tauri runtime status, in-memory latest report, single active Quick Scan, Tauri progress channel, and cancellation command.
- Replaced Quick Scan preview state with backend status, actual counters, findings, and scan issues while preserving the existing design tokens and navigation.
- Added explicit NOT IMPLEMENTED/UNAVAILABLE states for absent service and YARA-X production rules.
- Raised workspace MSRV to Rust 1.95 because YARA-X 1.25.0 requires it; pinned toolchain remains Rust 1.100.0.
- Sprint 1 remains NOT ACCEPTED: no SQLite, production YARA rules, FreshClam activation, service/named pipe, full/custom scan, quarantine, or installer validation.
