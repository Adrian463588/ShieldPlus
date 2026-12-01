# Revision 10 plan

## Scope

Capture a bounded Sprint 1 regression evidence slice without modifying production source: direct FreshClam update, actual ClamAV runtime test on a benign fixture, native Quick Scan against an isolated test profile, and SQLite persistence inspection.

## Sequence

1. Confirm baseline commit and allocate the next unused revision folder.
2. Update ClamAV signatures in a dedicated temporary directory.
3. Run the ignored ClamAV runtime integration test with explicit executable/database paths.
4. Launch the native Tauri shell with temporary profile and app-data overrides.
5. Start Quick Scan in the UI; verify target scope, actual report, and SQLite job row.
6. Record exact observations, remaining gaps, and the acceptance gate.

## Non-goals

No EICAR, live malware, production-directory scan, service installation, YARA-X rule bundle, full/custom scan, quarantine, automatic update integration, monitoring, USB, scheduler, installer, or release work was performed.
