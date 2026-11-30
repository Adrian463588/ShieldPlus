# Wireframes and clickable prototype

## Editable design

`wireframes/ShieldPlus_Sprint_0.figcraft` is the editable native FigCraft file. It contains 29 named screen frames, 697 document nodes, grouped auto-layout sections, an accessibility review preset, and matching colors/radii from the proposed token set. `wireframes/sprint-0.figcraft-run.json` is the CLI input. FigCraft CLI 0.19.0 exported one PNG per frame under `evidence/screenshots/figcraft/`; its document audit returned score 100, 0 high/medium/low findings, 0 unchecked rules.

The frames are low-fidelity navigation/state layouts. The React/Tauri shell carries the high-fidelity implementation for the dashboard, scan journey states, and settings. Compare its screenshots in `evidence/screenshots/app/` after browser/native inspection.

## Clickable paths

All 29 screen links work in the local shell. The first-run, quick-scan design → progress design → illustrative results → quarantine empty path is linked. Settings theme persists locally. Every screen states that Sprint 0 does not perform its named operation. There is no simulated scan timer or invented result.

## Coverage and state treatment

The full screen list and per-screen state plan are in [SCREEN_INVENTORY](SCREEN_INVENTORY.md). Permission, destructive-action, offline, loading, error, degraded, pending, and recovery states are specified as patterns; no S0 code performs a privileged or destructive operation.

## Design integration limit

FigCraft MCP and Figma MCP were not exposed. The verified native FigCraft CLI was used; Craft Anything and ArtCraft were unavailable. No Figma cloud file/link is claimed. Local editable file and PNG exports are the fallback deliverables.

