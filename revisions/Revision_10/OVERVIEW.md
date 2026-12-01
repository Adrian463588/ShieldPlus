# Revision 10 — Isolated native Quick Scan evidence

- **Date:** 2026-12-01 (UTC)
- **Baseline commit:** `6d9a0c048f8a3455f9daca01fef2e1dcde65cab0`
- **Branch:** `main`
- **Owner:** Codex
- **Feature IDs:** E01-F01, E01-F05, E01-F06, E03-F01 (partial evidence only)
- **Status:** One isolated native scan slice verified; Sprint 1 and Sprint 2 remain unaccepted; Sprint 3–7 entry remains blocked.

## Goal and scope

Verify that the existing Windows Tauri shell can invoke the actual ClamAV executable over an isolated benign test profile, show the backend report, and persist the scan job in a temporary SQLite database. Separately verify direct FreshClam database acquisition and the ignored ClamAV runtime integration test against the same local signatures.

This revision records evidence only. It adds no antivirus behavior, service, IPC boundary, database migration, update manager, quarantine behavior, or protection claim. Production source remains in the repository and is not copied into this revision.

## Verified slice

- FreshClam 1.5.3 updated and validated an isolated signature database; the active signature generation was 28197.
- The `clamav_runtime` integration test scanned the repository's benign text fixture with the actual configured ClamAV executable and database.
- The native Tauri Quick Scan used isolated Downloads, Desktop, temp, and startup paths. Its report showed ClamAV `Clean`, YARA-X `Unavailable`, and overall `Unknown` with partial coverage.
- The report showed 615 scanned, 0 skipped, 0 detected, and 0 errors. SQLite contained one `quick` job with status `partial` and those counts; no detection rows were present.
- The UI correctly withheld a complete protection claim because YARA-X rules and the Windows Security Service are unavailable.

The test profile redirected the process temp directory while WebView2/Tauri ran. The scanner therefore encountered generated temporary files as well as the single benign Downloads fixture; 615 is the observed run count, not a clean-machine benchmark or per-fixture count.

## Evidence index

- [Acceptance](ACCEPTANCE.md) · [test results](TEST_RESULTS.md) · [plan](PLAN.md) · [toolchain](TOOLCHAIN.md) · [handoff](HANDOFF.md)
- [Native Quick Scan and SQLite record](evidence/test-results/E01-F01_TC-E01-F01_2026-12-01T005819Z.md)
- [Raw ClamAV runtime test log](evidence/raw-logs/E01-F01_TC-CLAMAV-RUNTIME_2026-12-01T010015Z.txt)
- [Raw FreshClam update log](evidence/raw-logs/E03-F01_TC-FRESHCLAM-CLI_2026-12-01T004002Z.txt)

## Gate

This is not acceptance of any full feature row. The detailed status and missing evidence are in [acceptance](ACCEPTANCE.md). Sprint 3–7 implementation must wait for Sprint 1 and Sprint 2 acceptance.
