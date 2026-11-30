# Spec-driven workflow and agent tools
1. Inspect existing AGENTS, skills, lockfiles, git status and available executables; record versions and source. Never install arbitrary similarly named packages.
2. Spec Kit initial constitution, specify, plan and tasks using actual installed commands; create canonical baseline. Constitution: local-first, least privilege, evidence, accessibility, simplicity, open licensing.
3. For every change use OpenSpec proposal, design, spec delta, tasks and validation; link baseline instead of duplicate requirements. Archive only after evidence and approved spec merge.
4. Superpowers: brainstorm constraints, write plan, TDD for deterministic logic, isolated worktrees, systematic debugging, independent review, verification before completion.
5. RTK compresses routine tool output, not authoritative logs; Caveman concise communication; Ponytail removes unnecessary abstractions; Anti AI Slop reviews actual screenshots and interaction states. Craft Anything CLI is optional scaffolding only, canonical candidate storytold/craft-anything identified; verify installed version and capabilities before execution or mark BLOCKED, proceed with official Cargo/Tauri tooling. No security-sensitive auto-generated code accepted without review.
6. Map requirement ID -> task -> code -> test -> evidence -> status. Agent ownership: service/IPC, scanner, UI, Windows integration, verification/release; shared contracts owned by integrator. Merge only after relevant tests. No automatic push unless requested.

Change template: Why / Scope / Non-goals / Requirement IDs / Threat impact / Design / Tasks / Given-When-Then / Evidence / Rollback / Status.

Example: Given UI closed and service running, when a removable drive mounts, then a real scan job is created and logged; removal yields cancelled/partial, not clean. No assertion of pre-access block in S2.


## Revision 02 alignment
Canonical product feature IDs and business rules: [PRD](PRD.md); architecture and proposed ERD extensions: [ARCHITECTURE](ARCHITECTURE.md); [traceability](REQUIREMENTS_TRACEABILITY.md). Use [agent tool registry](AGENT_TOOLCHAIN.md), [revision workflow](REVISION_WORKFLOW.md) and [wireframe workflow](WIREFRAME_WORKFLOW.md) for current governance. Historical baseline remains intact; proposed schema/IPC additions require approved migration/change delta before implementation.
