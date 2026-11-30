# Requirement traceability for Revision 03

Canonical feature catalog and feature-to-test crosswalk: [`docs/REQUIREMENTS_TRACEABILITY.md`](../../docs/REQUIREMENTS_TRACEABILITY.md). Sprint 0 requirement IDs and evidence: `docs/ACCEPTANCE_MATRIX.md`, [ACCEPTANCE](ACCEPTANCE.md).

| Requirement | Acceptance evidence | Test/evidence | Status at handoff |
|---|---|---|---|
| FND-01 — Product and governance baseline | Constitution, product scope, target-sprint backlog, dependency/test crosswalk | `TC-FND-01`; PRD, roadmap, traceability review | Pending final audit |
| FND-02 — Architecture/security foundation | Trust boundaries, contracts, status behavior, ERD authority, ADRs | `TC-FND-02`; architecture/security review | Pending independent security review |
| FND-03 — Reference research and IA | Source-linked competitor findings, journeys, sitemap, 29-screen inventory | `TC-FND-03`; documents and screenshots | Pending link/coverage audit |
| FND-04 — UX/design/prototype | Tokens, editable FigCraft frames, screen routes, keyboard/theme states | `TC-FND-04`; FigCraft audit and browser journey | Pending browser/native visual result |
| FND-05 — Buildable shell | Rust contract, Tauri IPC host, React shell, tests and locked build | `TC-FND-05`; command logs and app screenshot | Pending full Windows build result |
| FND-06 — Tooling/CI foundation | Scripts, lockfiles, pinned CI actions, deny/audit config | `TC-FND-06`; workflow and toolchain review | Pending local audit-tool results |
| FND-07 — Feasibility and residual risks | Official-source review; native experiment gates | `TC-FND-07`; feasibility matrix | Documentation done; native spikes deferred |

