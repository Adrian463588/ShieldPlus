# Revision 08 — Durable Quick Scan report slice

Date: 2026-12-01

Branch: `codex/sprint-1-durable-scan-history`

Baseline commit: `64dd6d2` (Revision 07 CI-audit correction); the feature branch is rebased onto this commit before publication.

## Outcome

This revision adds versioned SQLite persistence for terminal Quick Scan reports, findings, and scan issues. The latest report can be read after the desktop database is reopened. The existing UI now identifies the engine associated with a finding and no longer describes the report as process-memory-only.

This is a narrow prerequisite slice. The unprivileged Tauri desktop process is still the SQLite writer because the Windows Security Service and authenticated service IPC do not exist. That is an explicit interim deviation, not acceptance of the service-owned writer architecture. Sprint 1 and Sprint 2 remain unaccepted; Sprint 3 remains blocked at its entry gate.

## Change set

- Atomic schema migration (`user_version=1`) for `scan_job`, `scan_result`, and `detection`, with foreign keys and indexes.
- Transactional report persistence, typed load, report-size bound, and unique UUID scan job IDs.
- `get_last_scan` now reads from SQLite; scan completion is reported as an error if its report cannot be persisted.
- Finding contracts carry actual engine attribution (`ClamAv` or `YaraX`). Current runtime finding generation uses ClamAV only; YARA-X remains unavailable in production scanning.
- Reuses the approved Scan Results frame/tokens; no layout redesign.

## Evidence summary

- Rust format, Clippy, and workspace tests: VERIFIED (21 passed, 1 ignored).
- Scan-history tests: VERIFIED (5 passed, including concurrent first-open migration, file reopen, rollback, and size bound).
- Frontend typecheck, lint, tests (6), and Vite build: VERIFIED.
- Tauri no-bundle release build: VERIFIED; exit 0, `target/release/shieldplus-desktop.exe` built. No installer or bundle was produced.
- ClamAV runtime fixture: NOT RUN; the configured executable and database are absent at the expected paths in this environment.
- Service, native UI end-to-end, USB, scheduler, installer, security audit, and performance measurements: NOT RUN or BLOCKED; see [acceptance](ACCEPTANCE.md).

## Authority

Root product and architecture documents remain canonical. This revision records implementation evidence and deltas only. See [plan](PLAN.md), [traceability](REQUIREMENTS_TRACEABILITY.md), [test results](TEST_RESULTS.md), and [handoff](HANDOFF.md).
