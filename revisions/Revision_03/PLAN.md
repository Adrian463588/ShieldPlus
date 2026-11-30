# Sprint 0 execution plan

## Baseline and scope

Use the current root docs as Revision 02 baseline. Keep PRD authoritative; use Spec Kit for baseline structure and OpenSpec for the single proposed foundation delta. Do not duplicate feature specs or implement antivirus engines.

## Work slices

| Slice | Output | Acceptance |
|---|---|---|
| FND-01 Product baseline | Constitution, personas, scope, backlog, MVP, DoR/DoD | PRD and traceability align; approval status explicit |
| FND-02 Architecture/security | Boundaries, contracts, diagrams, risks | UI/service/worker/data trust boundaries explicit; no privilege escalation in shell |
| FND-03 Research/IA | Competitor matrix, journeys, sitemap, screen inventory | Source-linked observations; all planned screens mapped |
| FND-04 Design/prototype | Tokens, original asset, FigCraft frames, accessible UI | All 29 frames export; clickable navigation; prototype labels visible |
| FND-05 Scaffold | Rust contracts, Tauri shell, React UI | Windows build and unit/type/UI checks pass; no scan/service claims |
| FND-06 DevSecOps | Lockfiles, CI, lint/audit configuration, tool inventory | Pinned direct dependencies and workflow actions; tool limitations recorded |
| FND-07 Feasibility | Official documentation review and minimal IPC proof | Verified facts separated from unrun native experiments |

## Sequence

1. Inspect instructions, current tree, docs, dependencies, and tools.
2. Reconcile scope and traceability before code.
3. Research references and define information architecture and screens.
4. Create tokens, editable wireframes, then implement a matching minimal shell.
5. Run applicable checks and inspect browser/native outputs.
6. Record evidence, blockers, residual risk, and Sprint 1 handoff. Stop at the Sprint 0 review gate.

## Definition of Ready

Each implementation feature has a unique ID, priority scoped to a release slice, owner, dependency, acceptance test, and target sprint. Trust boundaries, failure states, data source, permissions, rollback, and evidence expectations are known. Open blockers are named rather than hidden.

## Definition of Done

Acceptance criteria pass on their declared platform with command/scenario, exit code, fixture, expected/actual result, and evidence path. Security and product review are separately recorded. Unsupported behavior remains explicit. No release or protection efficacy claim is made without production evidence.

