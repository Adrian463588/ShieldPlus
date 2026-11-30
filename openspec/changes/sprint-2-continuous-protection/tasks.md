# Tasks

All tasks are unchecked. Sprint 1 gate is blocking; no Sprint 2 task is accepted until its dependencies pass.

## Sprint 1 prerequisite gate

- [ ] Recover the service host and authenticated IPC; test service lifecycle and authorization in a disposable VM.
- [ ] Add service-owned SQLite migrations and crash/restart persistence.
- [ ] Wire production YARA-X rules with provenance; implement verified FreshClam and rule activation/rollback.
- [ ] Complete Quick/Full/Custom Scan acceptance and safe traversal/cancellation.
- [ ] Complete quarantine, restore, deletion, exclusions, journaling, and authorization.
- [ ] Validate installer/service install and removal in a disposable VM.

## Sprint 2 implementation

- [ ] E04-F01: choose watcher adapter by bounded Windows POC; implement coverage, overflow reconciliation, dedupe, stable-file checks, scan handoff, persistence, and notifications.
- [ ] E04-F02: register and enumerate storage devices; resolve stable volume identity; implement policy, mount wait, scan progress/cancel, removal handling, history, and duplicate suppression.
- [ ] E04-F03: implement one persistent service-owned scheduler with missed-run recovery, DST/clock-change handling, duplicate prevention, cancellation, restart, and sleep/resume behavior.
- [ ] E04-F04: implement bounded resource profiles and demonstrate baseline protection remains enabled while work is throttled/deferred.
- [ ] Extend typed contracts and frontend resynchronization; preserve accessible states and existing visual design.
- [ ] Run native Windows service, filesystem, USB, scheduler, security-negative, recovery, performance, and installer tests; save raw evidence.
- [ ] Complete independent security, architecture, and UI review; update traceability and acceptance.

## Validation

- [ ] Run OpenSpec CLI validation when the CLI is installed.
- [ ] Mark each requirement VERIFIED, FAILED, BLOCKED, or NOT RUN from current evidence.
