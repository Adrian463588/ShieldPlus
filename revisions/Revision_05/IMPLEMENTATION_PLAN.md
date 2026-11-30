# Sprint 2 Implementation Plan

Status: Proposed; gated before implementation. Canonical feature requirements remain in docs/PRD.md. The existing Spec Kit constitution and Sprint 0 plan/spec/tasks remain in .specify/ and specs/001-sprint-0-foundation; this change uses OpenSpec for the Sprint 2 delta rather than creating a second product baseline. This plan specifies order and evidence, not completion.

## Gate 0 — Repair Sprint 1 P0 dependencies

1. Establish the restricted Windows service host, lifecycle, identity, health, and authenticated local IPC. Verify ACL, remote rejection, caller token handling, per-operation authorization, bounded messages, and frontend reconnection.
2. Add the service-owned SQLite writer and versioned migration path. Keep the existing schema authoritative; test transactions, recovery, retention, and single-writer behavior.
3. Complete engine readiness: production YARA-X rules with provenance and integrity verification, actual runtime wiring, FreshClam staging and activation, generation tracking, offline behavior, and rollback.
4. Finish on-demand scan behavior: packaged engine configuration, Full and Custom Scan, safe traversal and reparse handling, progress, cancellation, history, error coverage, and release configuration.
5. Finish quarantine, restore, delete, exclusions, operation journal, authorization, collision handling, and crash recovery.
6. Complete installer/uninstaller ownership and lifecycle tests on a disposable Windows VM.

Exit condition: all blocking Sprint 1 requirements in REQUIREMENTS_TRACEABILITY.md have evidence and are accepted. Do not start service-dependent monitoring or remediation beforehand.

## Gate 1 — Service reliability

Add SCM start/recovery and shutdown handling, heartbeat, bounded restart behavior, sleep/resume/shutdown recovery, scanner-worker supervision, and health persistence. Test install, start, stop, crash recovery, frontend close/reopen, and uninstall only in a disposable authorized VM.

## Gate 2 — Continuous file monitoring (E04-F01)

Choose a supported Windows watcher in a bounded POC. Normalize create/write/rename events, deduplicate and debounce them, validate paths and identities, wait for stable files, enqueue bounded work, and run the existing production scan pipeline. Queue overflow or monitoring restart must trigger reconciliation and mark coverage degraded until it completes. Persist actual events and outcomes. Never claim pre-execution blocking.

## Gate 3 — Removable storage auto-scan (E04-F02)

Register for device notifications, enumerate volumes already present, resolve stable device and volume identity, deduplicate arrival races, apply policy, wait for mount readiness, and start a cancellable scan. Device removal yields Cancelled/Partial, never Clean. Do not execute autorun content.

## Gate 4 — Service scheduler and resource policies (E04-F03, E04-F04)

Use one service-owned persisted scheduler unless a tested boot-time requirement justifies Task Scheduler. Define UTC persistence and local-time recurrence behavior across clock changes and DST. Prevent equivalent duplicate scans, recover missed runs once, and throttle or defer noncritical work without silently disabling protection.

## Gate 5 — Frontend and acceptance

Add typed Tauri actions and channels, reconnect-and-resynchronize status, explicit pending/applied/failed states, actual device/job/history data, and accessible recovery states. Complete native Windows tests for service, filesystem, USB, reboot, sleep/resume, schedule, negative IPC, queue overflow, cancellation, and resource measurements.

## Current gates

Gate 0 is not complete. Current source has no service, persistent storage, production YARA rule set, FreshClam activation, quarantine, Full Scan, or Custom Scan. This revision therefore implements no production Sprint 2 feature.
