# Sprint 0 foundation specification

Status: proposed; Revision 03. Product requirements remain authoritative in `docs/PRD.md`.

## Scope

Establish a reviewable project foundation for Windows 11 x64: product governance, traceability, research, UX architecture, an editable wireframe/prototype, a minimal Rust/Tauri shell, and CI/test scaffolding. No detection engine, Windows service, driver, firewall enforcement, or production security status is implemented in this sprint.

## Requirement index

The feature IDs, priorities, dependencies, target sprint, and acceptance criteria for this scope are `FND-01` through `FND-07` in `docs/PRD.md`. Their proposed OpenSpec delta is `openspec/changes/sprint-0-foundation/specs/project-foundation/spec.md`.

## Existing baseline

The existing PRD, architecture, schema, IPC, security policy, threat model, and test plan remain the product baseline. See `docs/REQUIREMENTS_TRACEABILITY.md` for feature-to-test mapping. Do not treat a design prototype or shell health response as a production security result.

## Acceptance

- All Sprint 0 requirement IDs link to a plan task, test ID, and evidence/status record.
- FND-07 feasibility review links each requested native technology and license risk to official evidence, a POC result, or an explicit blocker.
- The Rust/Tauri shell builds with a read-only foundation status and no scanner or privileged service operation.
- Every planned navigation destination is represented in the design artifact; critical journeys are clickable and labelled as prototype-only.
- Unknown, unsupported, offline, and failed states are explicit.
- OpenSpec CLI validation remains `BLOCKED` until the CLI is available; manual structural review is recorded separately.
