# Spec Kit baseline index

`docs/PRD.md` is the authoritative product requirement baseline. This Spec Kit area records the Sprint 0 planning artifacts and points to that baseline; it does not copy the full product feature catalog.

- Constitution: `.specify/memory/constitution.md`
- Sprint 0 spec: `specs/001-sprint-0-foundation/spec.md`
- Plan: `specs/001-sprint-0-foundation/plan.md`
- Tasks: `specs/001-sprint-0-foundation/tasks.md`
- Product source: `docs/PRD.md`
- Architecture/security sources: `docs/ARCHITECTURE.md`, `docs/SECURITY.md`, `docs/THREAT_MODEL.md`, `docs/IPC_CONTRACT.md`, and `docs/DATA_SCHEMA.md`

The installed Spec Kit CLI was inspected and `specify check` passed. `specify init --here` declined to modify this non-empty root without `--force`; existing AGENTS instructions were preserved. These artifacts use Spec Kit's baseline separation without applying a force merge.
