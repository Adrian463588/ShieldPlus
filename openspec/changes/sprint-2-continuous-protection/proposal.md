# Sprint 2 — Continuous Protection, Devices, and Background Jobs

Status: User-requested scope recorded as a proposed delta; implementation, product acceptance, and OpenSpec-CLI validation are pending. Canonical product requirements remain docs/PRD.md and feature IDs E04-F01 through E04-F04. This change must not duplicate or replace that baseline.

## Why

The current workspace only has a desktop-process development Quick Scan. It lacks the service-owned scanner pipeline, persistent jobs/events, authenticated service IPC, current verified definitions, response path, and lifecycle required for independent monitoring, USB scanning, or schedules. Sprint 1 acceptance must be repaired first.

## Change

After Sprint 1 P0 acceptance, add service-owned filesystem event scanning, removable-storage detection and automatic scan policy, persisted background schedules, recovery/reconciliation, resource profiles, and typed frontend synchronization. Preserve the existing UI and contracts unless a tested requirement requires a delta.

## Guardrails

- No cloud backend, local HTTP server, arbitrary shell, frontend filesystem privilege, or duplicate scheduler.
- Never weaken Defender, UAC, Secure Boot, HVCI, or Firewall.
- User-mode monitoring is post-event scanning, not guaranteed pre-execution blocking or kernel enforcement.
- An unknown, inaccessible, skipped, incomplete, cancelled, or failed scan is never Clean.
- Service authorization, volume/file identity validation, bounded resources, and durable recovery are release gates.
- Do not expose features as working before backend confirmation.

## Dependencies

E00-F03, E01-F01 through E01-F06, E02-F01 through E02-F03, and E03-F01/E03-F02 must meet their Sprint 1 acceptance before service-dependent Sprint 2 behavior is accepted. See revisions/Revision_05/IMPLEMENTATION_PLAN.md.
