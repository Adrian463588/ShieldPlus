# Handoff — Sprint 2 Gate

Revision_05 is a regression and readiness package, not a completed Sprint 2 implementation. No production source changed and no Git commit was created because the workspace has no .git directory.

## Required next work

1. Close Sprint 1 P0 gaps in the order in IMPLEMENTATION_PLAN.md. Keep the UI unprivileged and the service as the only durable writer.
2. Validate service identity, named-pipe ACL/token authorization, SQLite recovery, production rule provenance, verified database activation, and quarantine before accepting scanner responses.
3. Only then implement the service-owned monitor, removable-volume scan, scheduler, resource profiles, and frontend resynchronization.
4. Use a disposable Windows VM for service install/recovery, USB, restart, sleep/resume, update, quarantine, and installer tests. Do not weaken Defender or other Windows protections.
5. Record measurements and native screenshots/logs as actual evidence. Do not claim complete coverage or on-access enforcement from user-mode notifications.

## Sprint 3 dependency

The canonical E05 firewall, network-monitor, DNS, and browser requirements remain in docs/PRD.md for Sprint 3. Begin that sprint only after E04-F01 through E04-F04 are accepted and the service/IPC foundations pass their negative security tests. This handoff does not duplicate those requirements or authorize Sprint 3 implementation.
