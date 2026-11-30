# Acceptance tracker
Revision 03: legacy runtime rows remain NOT RUN unless their target-sprint evidence exists. Sprint 0 rows track the foundation scope separately; do not infer security efficacy from prototype or shell checks.
| Requirement | Implementation path | Test command / scenario | Evidence path | Status | Blocker/owner |
|---|---|---|---|---|---|
| AV-01 | — | — | — | NOT RUN | — |
| AV-02 | — | — | — | NOT RUN | — |
| AV-03 | — | — | — | NOT RUN | — |
| UP-01 | — | — | — | NOT RUN | — |
| RT-01 | — | — | — | NOT RUN | — |
| USB-01 | — | — | — | NOT RUN | — |
| SC-01 | — | — | — | NOT RUN | — |
| NET-01 | — | — | — | NOT RUN | — |
| WEB-01 | — | — | — | NOT RUN | — |
| BEH-01 | — | — | — | NOT RUN | — |
| RTP-01 | — | — | — | NOT RUN | — |
| PRIV-01 | — | — | — | NOT RUN | — |
| PRIV-02 | — | — | — | NOT RUN | — |
| VUL-01 | — | — | — | NOT RUN | — |
| SYS-01 | — | — | — | NOT RUN | — |
| SYS-02 | — | — | — | NOT RUN | — |
| SYS-03 | — | — | — | NOT RUN | — |
| OPS-01 | — | — | — | NOT RUN | — |
| REL-01 | — | — | — | NOT RUN | — |

## Sprint 0 foundation acceptance

| Requirement | Implementation path | Test command / scenario | Evidence path | Status | Blocker/owner |
|---|---|---|---|---|---|
| FND-01 | `.specify/memory/constitution.md`, `docs/PRD.md`, Revision 03 | TC-FND-01: inspect canonical baseline, feature IDs, sprint/priority/DoR/DoD crosswalk | `revisions/Revision_03/` | NOT RUN | Product-owner approval pending |
| FND-02 | `docs/ARCHITECTURE.md`, `docs/DATA_SCHEMA.md`, `docs/IPC_CONTRACT.md`, `docs/THREAT_MODEL.md` | TC-FND-02: verify boundaries, schema authority, ADR and unsupported behavior | `revisions/Revision_03/ARCHITECTURE_REVIEW.md` | NOT RUN | Security review pending |
| FND-03 | Revision 03 research and UX docs | TC-FND-03: check primary sources, sitemap, journeys, flows, and screen coverage | `revisions/Revision_03/COMPETITOR_ANALYSIS.md` | NOT RUN | Research review pending |
| FND-04 | `design/` and Revision 03 wireframes/prototype | TC-FND-04: FigCraft export/render, manual visual and accessibility inspection, critical journey links | `revisions/Revision_03/evidence/screenshots/` | NOT RUN | FigCraft MCP disconnected; CLI fallback available |
| FND-05 | `Cargo.toml`, `crates/contracts`, `apps/desktop` | TC-FND-05: format, clippy, Rust tests, npm checks, Tauri build, browser smoke | `revisions/Revision_03/evidence/test-results/` | NOT RUN | No service or antivirus engine in scope |
| FND-06 | `.github/workflows`, `deny.toml`, `.config/nextest.toml` | TC-FND-06: inspect scripts, lockfiles, CI config, and tool inventory | `revisions/Revision_03/TOOLCHAIN.md` | NOT RUN | OpenSpec and some Cargo extensions unavailable |
| FND-07 | Revision 03 feasibility review | TC-FND-07: verify official source claims and mark native POC prerequisites | `revisions/Revision_03/TECHNICAL_FEASIBILITY.md` | NOT RUN | Windows service/driver lab not configured |


## Revision 02 alignment
Canonical product feature IDs and business rules: [PRD](PRD.md); architecture and proposed ERD extensions: [ARCHITECTURE](ARCHITECTURE.md); [traceability](REQUIREMENTS_TRACEABILITY.md). Use [agent tool registry](AGENT_TOOLCHAIN.md), [revision workflow](REVISION_WORKFLOW.md) and [wireframe workflow](WIREFRAME_WORKFLOW.md) for current governance. Historical baseline remains intact; proposed schema/IPC additions require approved migration/change delta before implementation.
