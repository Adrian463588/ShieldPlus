# Sprint 0–2 acceptance review

Sprint 0 foundation artifacts have partial acceptance evidence. Sprint 1 and Sprint 2 product gates remain **BLOCKED**. A verified build, test or document applies to its stated scenario. Keep [canonical feature IDs and criteria](../../docs/REQUIREMENTS_TRACEABILITY.md) in force.

| ID | Status | Evidence or remaining criterion |
|---|---|---|
| FND-01 | VERIFIED | Inspected the proposed [constitution](../../.specify/memory/constitution.md) and matched all 42 product IDs across the eight sprint PRDs and the canonical RTM. Product-owner approval is tracked separately. |
| FND-02 | VERIFIED | Architecture, schema, IPC and threat model boundaries are documented. Service implementation requires separate security verification. |
| FND-03 | VERIFIED | [Research and UX baseline](../Revision_03/COMPETITOR_ANALYSIS.md) and [screen inventory](../Revision_03/SCREEN_INVENTORY.md) cover the planned navigation. |
| FND-04 | NOT RUN | FigCraft reopened the 29 editable frames. Browser preview, keyboard Quick Scan navigation and theme persistence were checked. Detailed prototype journeys and complete accessibility acceptance remain open. |
| FND-05 | VERIFIED | Rust and frontend checks, [Windows native shell evidence](../Revision_10/TEST_RESULTS.md) and prior [Windows GitHub CI](https://github.com/Adrian463588/ShieldPlus/actions/runs/46550773882) cover the scaffold. |
| FND-06 | VERIFIED | Locked manifests, pinned CI and tool registry in use. CI completed dependency and licensing checks for the baseline. |
| FND-07 | VERIFIED | [Feasibility inventory](../Revision_03/TECHNICAL_FEASIBILITY.md) distinguishes documented architecture from pending native experiments. |
| E00-F01 | BLOCKED | The development installer built successfully. Interactive onboarding, missing-engine recovery and install/uninstall acceptance on a clean Windows 11 image still required. |
| E00-F02 | BLOCKED | Native UI showed Unknown with the service and YARA-X unavailable. Service disconnect and reconnect still require a real service. |
| E00-F03 | BLOCKED | Browser navigation observed at 1024×640. Tray, 100–200% DPI and background continuation require Windows lifecycle tests. |
| E01-F01 | NOT RUN | Quick Scan and mixed valid/missing targets tested in separate scenarios. Full per-location, permission and native UI cancellation matrix remains open. |
| E01-F02 | BLOCKED | Full Scan, bounded volume traversal and reparse handling absent. |
| E01-F03 | BLOCKED | Custom picker, authorized service scope and context integration absent. |
| E01-F04 | BLOCKED | Verified identity/hash and per-generation cache invalidation absent. |
| E01-F05 | BLOCKED | ClamAV diagnostics and benign YARA-X unit integration verified. Production rule source, verified generation, complete multi-engine flow and detection efficacy remain open. |
| E01-F06 | BLOCKED | Actual cancellation verified at adapter level and history on the previous native UI run. Service job ownership, restart recovery and IPC replay/reconnect acceptance remain open. |
| E02-F01 | BLOCKED | Service quarantine vault, checked file identity and crash journal absent. |
| E02-F02 | BLOCKED | Depends on verified quarantine vault and authorization. |
| E02-F03 | BLOCKED | Versioned exclusions and service authorization absent. |
| E03-F01 | BLOCKED | Direct FreshClam verification available. Application staging, verified activation and last-known-good rollback absent. |
| E03-F02 | BLOCKED | No approved signed rule bundle and trust policy. |
| E03-F03 | BLOCKED | Signed app/engine update chain and interrupted update recovery absent. |
| E03-F04 | BLOCKED | No trusted offline import implementation. |
| E04-F01 | BLOCKED | Depends on service/worker ownership and a verified scan pipeline. Watcher and reconciliation absent. |
| E04-F02 | BLOCKED | Stable identity, mount handling and native scan lifecycle absent. Physical USB acceptance requires a lab device. |
| E04-F03 | BLOCKED | Persistent service scheduler, DST/missed-run and boot recovery absent. |
| E04-F04 | BLOCKED | Service resource control and process-tree measurements absent. |
