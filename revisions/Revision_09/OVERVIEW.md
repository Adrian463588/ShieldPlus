# Revision 09 — Persisted Quick Scan history

- **Date:** 2026-12-01
- **Baseline:** `c6d5652509539bdbb0fd8ac96e467e16d12abab3`
- **Branch:** `codex/sprint-1-scan-history-list`
- **Feature IDs:** E01-F06 (partial implementation), E00-F02 (health-state separation)
- **Status:** slice implemented and locally verified; Sprint 1 and Sprint 2 remain unaccepted; Sprint 3–7 entry is blocked by prior gates.

## Goal and scope

Expose real persisted Quick Scan history in the existing Activity History destination. The backend returns bounded metadata pages and fetches full reports only when selected. Runtime health is no longer coupled to the latest-history read.

No schema migration, new dependency, new Tauri filesystem capability, service, scanner engine, quarantine action, generic event feed, export, or protection claim was added. The existing unprivileged desktop process remains the database writer.

## Changed areas

- Typed contracts, SQLite history queries, and in-process Tauri commands.
- React API, Activity History list/detail states, and truthful capability copy.
- Focused design spec and editable wireframe source.
- OpenSpec delta, canonical IPC/traceability docs, README status/link corrections, and this revision evidence.

## Evidence index

- [Implementation plan](IMPLEMENTATION_PLAN.md)
- [Backend](BACKEND_IMPLEMENTATION.md) · [frontend](FRONTEND_INTEGRATION.md) · [IPC](IPC_CONTRACT.md)
- [Test results](TEST_RESULTS.md) · [acceptance](ACCEPTANCE.md) · [security review](SECURITY_REVIEW.md)
- [Wireframe source](../../apps/desktop/design/wireframes/scan-history-list.svg)
- [Wireframe render](evidence/screenshots/activity-history-wireframe.png) — design preview only, not a runtime screenshot
- [Native smoke evidence](evidence/test-results/native-activity-smoke.md)

## Gate

This revision proves a bounded history read path and native empty state. It does not complete E01-F06 acceptance: service-owned storage, full scan flows, cancellation/failure recovery, export/redaction, production ClamAV/YARA-X readiness, quarantine, updates, and end-to-end content/detail paths remain open. Sprint 1 and Sprint 2 acceptance are still blocked; do not start Sprint 3.
