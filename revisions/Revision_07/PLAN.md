# Revision 07 plan

## Objective

Verify the entry conditions for Sprint 3 and preserve the proposed Sprint 3–7 requirements without representing them as implemented.

## Executed

1. Read the latest accepted Sprint 1–2 review (Revision 05), repository/release review (Revision 06), canonical traceability, OpenSpec Sprint 1–2 changes, and imported Sprint 3 PRD/prompt.
2. Ran the available local Rust, frontend, ClamAV benign-runtime, and Tauri build checks on Windows.
3. Recorded actual tool availability, feature dependencies, entry blockers, and narrow test results.
4. Added repository links to the planning pack and current gate review.

## Gate decision

**Stop at Sprint 3 entry.** Sprint 1–2 P0 capabilities are not accepted, so no E05 feature meets its entry dependency. Sprint 4–7 remain blocked by the transitive dependencies in `docs/sprints/TRACEABILITY.md`.

## Required next implementation work

Resume the existing P0 recovery plan before E05 implementation: service-owned scanning and authenticated service IPC; durable scan jobs/results; actual file-to-YARA-X pipeline with reviewed rule provenance; verified FreshClam/update activation and rollback; full/custom scan; safe quarantine/restore; then USB monitoring and scheduling. Implement one vertical slice at a time and update canonical requirement statuses only with acceptance evidence. Do not estimate effort before source-level design and dependency review.
