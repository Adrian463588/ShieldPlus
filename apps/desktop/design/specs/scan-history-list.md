# Persisted scan history list

Status: implementation slice for Sprint 1; source of truth is the current Rust/SQLite contract and the existing Activity screen.

## Goal

Show persisted Quick Scan jobs from SQLite in the existing Activity History destination. The desktop process remains the current writer; this slice does not claim the still-required Windows Service ownership or complete event history.

## Flow and states

| State | Behavior |
|---|---|
| Loading | Read one bounded page from the Tauri command and show a real loading message. |
| Empty | Explain that no Quick Scan reports are stored and link to Quick Scan. |
| Content | Show actual mode, timestamp, terminal status, scanned/skipped/detected/error counts; never infer that zero detections means Clean. |
| Detail | Load the selected persisted report by job ID and show its actual engine coverage, findings, targets, and issues. |
| Error | Show a recoverable storage/IPC error and a retry action; do not mark the bridge disconnected unless runtime health itself fails. |
| Browser preview | Explain that history requires the native desktop bridge; never substitute sample rows. |

## Interaction and accessibility

- Page size is fixed and bounded by the backend; Previous and Next are semantic buttons and disabled at the actual boundary.
- Each saved row has a keyboard reachable button to open its report. Loading, empty, content, and error use existing design tokens and card/list styles.
- Status is text; color is supplementary. Focus remains visible and reduced motion remains honored by existing global styles.
- No full-path export is introduced. The UI only displays paths inside the selected report already returned by the backend.

## Acceptance

- Page order and cursor metadata come from SQLite, not frontend mock data.
- Backend bounds page size and page index and binds all SQL values.
- A selected report is fetched by its persisted ID; missing IDs return empty rather than a fabricated result.
- Storage read failure does not change runtime IPC health state.
- No UI text claims complete scan history, clean protection, service persistence, or coverage beyond Quick Scan.

## Design source

Reuse `revisions/Revision_03/wireframes/ShieldPlus_Sprint_0.figcraft`, frame `27 · Activity history`, and the existing CSS tokens. The connected FigCraft MCP is not available in this session; a focused editable SVG wireframe and local FigCraft CLI render are used as the design delta. This design-only data must remain labelled as such.
